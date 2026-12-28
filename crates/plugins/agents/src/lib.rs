//! `agents` plugin (0.5): agent-state detection (REQ-AGT-001..004) on the daemon side, the
//! `femux agent …` subcommands (SPEC §9.3) and the inbox binding (REQ-UI-044, `prefix i`).

pub mod detect;
pub mod procfs;
pub mod tier;

use std::time::{Duration, Instant};

use femux_plugin::{
    Binding, CliArg, CliCommand, CliCore, CliFlag, CliInput, CliOutput, CliPlugin, ClientPlugin,
    Plugin, Table, pane_addresses, resolve_pane, type_into,
};
use femux_proto::msg as m;
use femux_proto::{Event, Response};
use serde_json::json;

pub use detect::{Agents, Settings};

pub fn plugin() -> Plugin {
    Plugin {
        name: "agents",
        client: Some(Box::new(Client)),
        daemon: Some(Box::new(Agents::new(Settings::load()))),
        cli: Some(Box::new(Cli)),
    }
}

/// The client side alone: the `prefix i` inbox binding.
pub fn client() -> Box<dyn ClientPlugin> {
    Box::new(Client)
}

struct Client;

impl ClientPlugin for Client {
    fn name(&self) -> &'static str {
        "agents"
    }
    fn bindings(&self) -> Vec<Binding> {
        vec![Binding {
            table: Table::Prefix,
            key: "i".into(),
            action: "inbox".into(),
        }]
    }
}

struct Cli;

fn pane_arg(help: &'static str) -> CliArg {
    CliArg {
        name: "pane",
        help,
        required: false,
    }
}

fn err(e: femux_proto::ErrorBody) -> String {
    e.message
}

/// The pane a command means: the argument (REQ-CLI-004), else `$FEMUX_PANE`.
fn pane_of(input: &CliInput, core: &mut dyn CliCore) -> Result<String, String> {
    match input.args.first() {
        Some(p) => resolve_pane(core, p),
        None => core
            .pane()
            .ok_or_else(|| "no pane: run inside femux or name one".to_owned()),
    }
}

fn info(core: &mut dyn CliCore, pane: &str) -> Result<m::PaneInfoOk, String> {
    match core.request(
        m::PaneInfo {
            pane_id: pane.to_owned(),
        }
        .into(),
    ) {
        Ok(Response::PaneInfo(i)) => Ok(i),
        Ok(other) => Err(format!("unexpected answer {other:?}")),
        Err(e) => Err(err(e)),
    }
}

/// `agent.*` of a pane as JSON, `state` defaulting to `idle`.
fn agent_json(i: &m::PaneInfoOk) -> serde_json::Value {
    let g = |k: &str| i.meta.get(k).cloned();
    json!({
        "pane_id": i.id,
        "session": i.session,
        "tab": i.tab,
        "name": g("agent.name"),
        "state": g("agent.state").unwrap_or_else(|| "idle".into()),
        "source": g("agent.source"),
        "since": g("agent.since").and_then(|s| s.parse::<u64>().ok()),
        "evidence": g("agent.evidence"),
    })
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

fn ago(since: Option<u64>) -> String {
    let Some(s) = since else {
        return "-".into();
    };
    let secs = now_ms().saturating_sub(s) / 1000;
    match secs {
        0..60 => format!("{secs}s"),
        60..3600 => format!("{}m", secs / 60),
        _ => format!("{}h", secs / 3600),
    }
}

/// Waits until the pane's `agent.state` is one of `until`; returns it, or `None` on timeout.
pub fn wait_for(
    core: &mut dyn CliCore,
    pane: &str,
    until: &[&str],
    timeout: Option<Duration>,
) -> Result<Option<String>, String> {
    core.request(
        m::EventsSubscribe {
            kinds: Some(vec!["pane.meta_changed".into(), "pane.exited".into()]),
            pane: Some(pane.to_owned()),
            ..Default::default()
        }
        .into(),
    )
    .map_err(err)?;
    // Subscribe first, then read, so a change in between is not lost.
    let i = info(core, pane)?;
    let state = i
        .meta
        .get("agent.state")
        .cloned()
        .unwrap_or_else(|| "idle".into());
    if until.contains(&state.as_str()) {
        return Ok(Some(state));
    }
    let deadline = timeout.map(|t| Instant::now() + t);
    loop {
        let left = match deadline {
            Some(d) => match d.checked_duration_since(Instant::now()) {
                Some(l) => Some(l),
                None => return Ok(None),
            },
            None => None,
        };
        match core.next_event(left) {
            Some(Event::PaneMetaChanged(c)) if c.pane_id == pane => {
                if let Some(s) = c.set.get("agent.state")
                    && until.contains(&s.as_str())
                {
                    return Ok(Some(s.clone()));
                }
            }
            Some(Event::PaneExited(e)) if e.pane_id == pane => {
                if until.contains(&"exited") {
                    return Ok(Some("exited".into()));
                }
                return Err(format!("pane {pane} exited"));
            }
            Some(_) => {}
            None if deadline.is_some() => return Ok(None),
            None => return Err("the daemon went away".into()),
        }
    }
}

/// The command that continues the conversation a hook recorded in `agent.session`
/// (`<agent>:<id>`). `None` for an agent without one, or an id that is not one.
fn resume_line(session: &str) -> Option<String> {
    let (agent, id) = session.split_once(':')?;
    let start = match agent {
        "claude-code" => "claude --resume",
        "codex" => "codex resume",
        "opencode" => "opencode --session",
        "cursor" => "cursor-agent --resume",
        "omp" => "omp --resume",
        _ => return None,
    };
    // Any program in the pane can set metadata: nothing but an id may reach the shell.
    let fine = id.starts_with(|c: char| c.is_ascii_alphanumeric())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b));
    fine.then(|| format!("{start} {id}"))
}

/// Types the resume command at a pane's prompt; the command, or why not.
fn resume(core: &mut dyn CliCore, i: &m::PaneInfoOk) -> Result<String, String> {
    let line = i
        .meta
        .get("agent.session")
        .ok_or("no agent of this pane reported a conversation (are its hooks installed?)")
        .and_then(|s| resume_line(s).ok_or("its agent cannot be resumed by femux"))?;
    // In the pane the command itself runs in, the shell reads the line right after.
    if i.fg_pid != i.pid && core.pane().as_deref() != Some(i.id.as_str()) {
        return Err(format!("{} is running there", i.fg_cmd));
    }
    core.request(type_into(&i.id, &line, true)).map_err(err)?;
    core.request(
        m::PaneSetMeta {
            pane_id: i.id.clone(),
            set: None,
            unset: Some(vec!["agent.interrupted".into()]),
        }
        .into(),
    )
    .map_err(err)?;
    Ok(line)
}

fn timeout_of(input: &CliInput) -> Result<Option<Duration>, String> {
    input
        .value("timeout")
        .map(|t| {
            t.trim_end_matches('s')
                .parse::<f64>()
                .ok()
                .filter(|s| *s >= 0.0)
                .map(Duration::from_secs_f64)
                .ok_or_else(|| format!("--timeout {t:?} is not a number of seconds"))
        })
        .transpose()
}

fn parse_states(s: &str) -> Result<Vec<&str>, String> {
    let v: Vec<&str> = s.split(',').map(str::trim).collect();
    match v.iter().find(|s| !tier::valid_state(s)) {
        Some(bad) => Err(format!(
            "unknown state {bad:?}; one of {}",
            tier::STATES.join(", ")
        )),
        None => Ok(v),
    }
}

impl CliPlugin for Cli {
    fn name(&self) -> &'static str {
        "agents"
    }

    fn commands(&self) -> Vec<CliCommand> {
        let timeout = CliFlag {
            name: "timeout",
            help: "Give up after this many seconds (exit 1)",
            value: true,
        };
        vec![
            CliCommand {
                name: "agent list",
                about: "List panes with an agent state",
                flags: vec![CliFlag {
                    name: "all",
                    help: "Include idle panes without an agent",
                    value: false,
                }],
                ..Default::default()
            },
            CliCommand {
                name: "agent wait",
                about: "Wait until a pane's agent reaches a state",
                args: vec![pane_arg(
                    "Pane id or address such as api:2.1 (default: this pane)",
                )],
                flags: vec![
                    CliFlag {
                        name: "until",
                        help: "State or comma-separated states (default: done,blocked,error)",
                        value: true,
                    },
                    timeout.clone(),
                ],
                ..Default::default()
            },
            CliCommand {
                name: "agent prompt",
                about: "Type text plus Enter into a pane's agent",
                args: vec![
                    CliArg {
                        name: "pane",
                        help: "Pane id or address such as api:2.1",
                        required: true,
                    },
                    CliArg {
                        name: "text",
                        help: "What to type",
                        required: true,
                    },
                ],
                flags: vec![
                    CliFlag {
                        name: "wait",
                        help: "Then wait until the agent is done, blocked or errors",
                        value: false,
                    },
                    timeout,
                ],
                ..Default::default()
            },
            CliCommand {
                name: "agent resume",
                about: "Continue the conversation a pane's agent had, for example after a restart",
                args: vec![pane_arg(
                    "Pane id or address such as api:2.1 (default: this pane)",
                )],
                flags: vec![CliFlag {
                    name: "all",
                    help: "In every pane whose agent was running when the daemon stopped",
                    value: false,
                }],
                ..Default::default()
            },
            CliCommand {
                name: "agent explain",
                about: "Print the evidence behind a pane's agent state",
                args: vec![pane_arg(
                    "Pane id or address such as api:2.1 (default: this pane)",
                )],
                ..Default::default()
            },
        ]
    }

    fn run(
        &self,
        cmd: &str,
        input: &CliInput,
        core: &mut dyn CliCore,
    ) -> Result<CliOutput, String> {
        match cmd {
            "agent list" => {
                let mut rows = Vec::new();
                for a in pane_addresses(core)? {
                    let Ok(i) = info(core, &a.id) else { continue };
                    if input.flag("all") || i.meta.contains_key("agent.state") {
                        let mut row = agent_json(&i);
                        row["address"] = json!(a.to_string());
                        rows.push(row);
                    }
                }
                let s = |v: &serde_json::Value| v.as_str().unwrap_or("-").to_owned();
                let text = rows
                    .iter()
                    .map(|r| {
                        format!(
                            "{:<14} {:<12} {:<8} {:<9} {}",
                            s(&r["address"]),
                            s(&r["name"]),
                            s(&r["state"]),
                            s(&r["source"]),
                            ago(r["since"].as_u64())
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                Ok(CliOutput {
                    text,
                    json: json!({ "agents": rows }),
                    attach: None,
                })
            }
            "agent wait" => {
                let pane = pane_of(input, core)?;
                let until = parse_states(input.value("until").unwrap_or("done,blocked,error"))?;
                match wait_for(core, &pane, &until, timeout_of(input)?)? {
                    Some(state) => Ok(CliOutput {
                        text: state.clone(),
                        json: json!({ "pane_id": pane, "state": state }),
                        attach: None,
                    }),
                    None => Err(format!("timed out waiting for {}", until.join("|"))),
                }
            }
            "agent prompt" => {
                let pane = pane_of(input, core)?;
                let text = input.args[1].clone();
                core.request(type_into(&pane, &text, true)).map_err(err)?;
                if !input.flag("wait") {
                    return Ok(CliOutput {
                        text: String::new(),
                        json: json!({ "pane_id": pane, "text": text }),
                        attach: None,
                    });
                }
                // The agent first has to pick the prompt up: wait for it to leave its
                // current state before waiting for the end.
                let start = info(core, &pane)?.meta.get("agent.state").cloned();
                let timeout = timeout_of(input)?;
                let t0 = Instant::now();
                let mut until = vec!["done", "blocked", "error", "exited"];
                if matches!(start.as_deref(), Some("done" | "blocked" | "error")) {
                    until = vec!["working"];
                    if wait_for(core, &pane, &until, timeout)?.is_none() {
                        return Err("timed out waiting for the agent to start".into());
                    }
                    until = vec!["done", "blocked", "error", "exited"];
                }
                let left = timeout.map(|t| t.saturating_sub(t0.elapsed()));
                match wait_for(core, &pane, &until, left)? {
                    Some(state) => Ok(CliOutput {
                        text: state.clone(),
                        json: json!({ "pane_id": pane, "text": text, "state": state }),
                        attach: None,
                    }),
                    None => Err("timed out waiting for the agent".into()),
                }
            }
            "agent resume" => {
                let all = input.flag("all");
                if all && !input.args.is_empty() {
                    return Err("give a pane or --all, not both".into());
                }
                let mut rows = Vec::new();
                if all {
                    for a in pane_addresses(core)? {
                        let Ok(i) = info(core, &a.id) else { continue };
                        if i.restored && i.meta.contains_key("agent.interrupted") {
                            rows.push((a.to_string(), a.id, resume(core, &i)));
                        }
                    }
                } else {
                    let pane = pane_of(input, core)?;
                    let i = info(core, &pane)?;
                    let line = resume(core, &i)?;
                    rows.push((pane.clone(), pane, Ok(line)));
                }
                let text = rows
                    .iter()
                    .map(|(at, _, r)| match r {
                        Ok(line) => format!("{at}  {line}"),
                        Err(e) => format!("{at}  not resumed: {e}"),
                    })
                    .collect::<Vec<_>>();
                let json = rows
                    .iter()
                    .map(|(_, id, r)| match r {
                        Ok(line) => json!({ "pane_id": id, "command": line }),
                        Err(e) => json!({ "pane_id": id, "error": e }),
                    })
                    .collect::<Vec<_>>();
                Ok(CliOutput {
                    text: if rows.is_empty() {
                        "no agent was interrupted".into()
                    } else {
                        text.join("\n")
                    },
                    json: json!({ "resumed": json }),
                    attach: None,
                })
            }
            "agent explain" => {
                let pane = pane_of(input, core)?;
                let i = info(core, &pane)?;
                let j = agent_json(&i);
                let text = match i.meta.get("agent.state") {
                    None => format!("{pane}: no agent state (idle)"),
                    Some(state) => format!(
                        "{pane}: {state} ({}, {} ago){}\n{}",
                        j["source"].as_str().unwrap_or("?"),
                        ago(j["since"].as_u64()),
                        j["name"]
                            .as_str()
                            .map_or(String::new(), |n| format!(", agent {n}")),
                        j["evidence"].as_str().unwrap_or("no evidence recorded")
                    ),
                };
                Ok(CliOutput {
                    text,
                    json: j,
                    attach: None,
                })
            }
            other => Err(format!("unknown command {other}")),
        }
    }
}

#[cfg(test)]
mod resume_tests {
    use super::resume_line;

    #[test]
    fn agt_006_only_an_id_reaches_the_shell() {
        assert_eq!(
            resume_line("claude-code:0f3a-11").as_deref(),
            Some("claude --resume 0f3a-11")
        );
        assert_eq!(resume_line("codex:a").as_deref(), Some("codex resume a"));
        assert_eq!(
            resume_line("omp:01-a").as_deref(),
            Some("omp --resume 01-a")
        );
        for bad in [
            "claude-code:x; ls",
            "claude-code:$(ls)",
            "claude-code:-x",
            "claude-code:",
            "claude-code:a\nb",
            "vim:a",
            "a",
        ] {
            assert_eq!(resume_line(bad), None, "{bad}");
        }
    }
}
