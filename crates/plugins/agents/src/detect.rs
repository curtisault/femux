//! The agents plugin's daemon side: tiered agent-state detection (REQ-AGT-001..004) written
//! to pane metadata as `agent.state`, `agent.source`, `agent.since`, `agent.name` and, for
//! `femux agent explain`, `agent.evidence`. It talks to the daemon only through the protocol
//! (REQ-PLUG-003) and runs wherever the daemon does (tier 2 reads that machine's `/proc`).

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::time::Duration;

use femux_plugin::DaemonPlugin;
use femux_plugin::log;
use femux_proto::msg as m;
use femux_proto::{Event, Request, Response};

use crate::procfs;
use crate::tier::{Source, Tracker, valid_state};

/// Commands treated as agents for tiers 2 and 3 (their `comm`, at most 15 characters).
pub const KNOWN_AGENTS: &[&str] = &[
    "claude",
    "codex",
    "opencode",
    "cursor-agent",
    "aider",
    "gemini",
    "goose",
    "amp",
    "crush",
    "qwen",
    "omp",
    "pi",
];

/// Agents whose hooks also tell when a question is answered. They may animate the screen while
/// they wait, so output says nothing about their `blocked`.
const TELLS_ANSWERS: &[&str] = &["omp"];

/// How long before its process is noticed an agent's own report still counts as its.
const EARLY_MS: u64 = 2000;

/// After `exited`, how long until `idle` (REQ-AGT-002: "exited then idle").
const EXITED_FOR_MS: u64 = 1000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub enabled: bool,
    pub blocked_after_ms: u64,
    pub hold_ms: u64,
    /// Tier 2 (Linux only, REQ-AGT-002 note).
    pub process_tier: bool,
    pub tick: Duration,
    /// `[agents] commands`: more commands treated as agents (0.12.0).
    pub commands: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings::from_config(&femux_config::Config::default())
    }
}

impl Settings {
    pub fn from_config(c: &femux_config::Config) -> Settings {
        Settings {
            enabled: c.agents.enabled,
            blocked_after_ms: c.agents.blocked_after_ms,
            hold_ms: c.agents.hold_ms,
            process_tier: cfg!(target_os = "linux"),
            tick: Duration::from_millis(250),
            commands: c.agents.commands.clone(),
        }
    }

    /// From `config.toml`; the defaults when it cannot be read.
    pub fn load() -> Settings {
        femux_config::Config::load(&femux_config::config_path())
            .map(|c| Settings::from_config(&c))
            .unwrap_or_default()
    }
}

#[derive(Debug, Default)]
struct Watch {
    shell_pid: u32,
    fg_pid: u32,
    /// The agent in the pane, from its foreground command or a hook.
    name: Option<String>,
    /// The agent the pane was started with as its command: it is the pane's own process, so
    /// no shell stands behind it (0.12.0).
    direct: Option<String>,
    tracker: Tracker,
    /// A tier above 3 speaks for this agent: tier 3 stays quiet (REQ-AGT-003).
    tier12: bool,
    last_output: u64,
    /// Output seen since tier 3 last judged a silence.
    burst: bool,
    exited_at: Option<u64>,
    /// This plugin's latest writes (state, source, since), to recognise its own
    /// `pane.meta_changed`; more than one can be on its way back.
    written: VecDeque<(String, &'static str, u64)>,
    /// The agent's process while it is in the foreground, 0 otherwise: the shell coming back
    /// is an exit only after one was.
    agent_pid: u32,
    /// When tier 1 last spoke with no agent process noticed yet: a program can report its state
    /// before the foreground check sees it.
    early: Option<u64>,
    evidence: String,
    asking: bool,
    /// Tier 2's reading of the screen for the silence that began at this output time: the
    /// state and the line it rests on (0.11.0).
    judged: Option<(u64, &'static str, String)>,
    /// When the screen was last read to check a tier 1 `blocked`.
    checked_at: u64,
    /// Which tier a pending screen read is for; `Hook` checks a tier 1 `blocked`.
    screen_for: Option<Source>,
    /// When `agent.evidence` was last written.
    evidence_at: u64,
}

impl Watch {
    /// Blocked on a question whose answer a hook will report: no lower tier may end it.
    fn awaits_hook(&self) -> bool {
        self.name
            .as_deref()
            .is_some_and(|n| TELLS_ANSWERS.contains(&n))
            && self
                .tracker
                .current
                .as_ref()
                .is_some_and(|c| c.source == Source::Hook && c.state == "blocked" && c.at != 0)
    }
}

pub fn is_agent(cmd: &str) -> bool {
    KNOWN_AGENTS.contains(&cmd)
}

/// The agent an interpreter runs (`node /opt/homebrew/bin/gemini`), from its arguments.
fn script_of(args: &str) -> Option<String> {
    let script = args
        .split_whitespace()
        .skip(1)
        .find(|a| !a.starts_with('-'))?;
    let base = script.rsplit('/').next()?;
    let base = [".js", ".mjs", ".cjs", ".py", ".ts"]
        .iter()
        .find_map(|e| base.strip_suffix(e))
        .unwrap_or(base);
    Some(base.to_owned())
}

fn is_interpreter(cmd: &str) -> bool {
    let c = cmd.to_ascii_lowercase();
    ["node", "bun", "deno"].contains(&c.as_str()) || c.starts_with("python")
}

fn args_of(pid: u32) -> Option<String> {
    if cfg!(target_os = "linux") {
        let b = std::fs::read(format!("/proc/{pid}/cmdline")).ok()?;
        return Some(String::from_utf8_lossy(&b).replace('\0', " "));
    }
    let out = std::process::Command::new("ps")
        .args(["-o", "args=", "-p", &pid.to_string()])
        .output()
        .ok()?;
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

const YES_NO: &[&str] = &[
    "(y/n)",
    "[y/n]",
    "(yes/no)",
    "[yes/no]",
    "(y)es/(n)o",
    "press enter",
];

/// Whether a line asks yes/no. Above the last row only a line with nothing after the question
/// counts: `Proceed? (y/n) y` has its answer.
fn asks_yes_no(line: &str, last: bool) -> bool {
    let low = line.to_lowercase();
    let end = low.trim_end_matches([' ', ':', '>', '?', '.']);
    YES_NO.iter().any(|p| {
        if last {
            low.contains(p)
        } else {
            end.ends_with(p)
        }
    })
}

/// Whether a screen line offers a choice with one selected, as agents' permission prompts do:
/// `❯ 1. Yes`, `› 2. No`, `> 1. Allow`.
pub fn selected_choice(line: &str) -> bool {
    let l = line.trim_start();
    let Some(rest) = ['❯', '›', '>'].iter().find_map(|m| l.strip_prefix(*m)) else {
        return false;
    };
    let rest = rest.trim_start();
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    digits > 0 && rest[digits..].starts_with(". ")
}

/// How tiers 2 and 3 read a silent agent's screen (REQ-AGT-002, REQ-AGT-003): `blocked` with the line when one of the last eight non-blank rows offers a
/// selected choice or asks yes/no; `done` with the last line otherwise. A lone `>` or `❯` is
/// the agent's own input prompt, and a question in its answer is not a question to the user.
pub fn judge_screen(rows: &[String]) -> (&'static str, String) {
    let tail: Vec<&String> = rows
        .iter()
        .filter(|r| !r.trim().is_empty())
        .rev()
        .take(8)
        .collect();
    let asks = |(i, l): &(usize, &&String)| selected_choice(l) || asks_yes_no(l, *i == 0);
    match tail.iter().enumerate().find(asks).map(|(_, l)| l) {
        Some(l) => ("blocked", l.trim().to_owned()),
        None => (
            "done",
            tail.first()
                .map(|l| l.trim().to_owned())
                .unwrap_or_default(),
        ),
    }
}

fn screen_rows(lines: &[Vec<m::Cell>]) -> Vec<String> {
    lines
        .iter()
        .map(|l| {
            l.iter()
                .map(|c| if c.ch.is_empty() { " " } else { c.ch.as_str() })
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect()
}

pub struct Agents {
    pub settings: Settings,
    panes: HashMap<String, Watch>,
    now: u64,
    /// When this plugin started, ms since epoch: agent states older than it are from before a
    /// restart (0.12.0).
    started: u64,
}

impl Agents {
    pub fn new(settings: Settings) -> Agents {
        Agents {
            settings,
            panes: HashMap::new(),
            now: 0,
            started: 0,
        }
    }

    /// The agent a foreground command is: a known name, one from `[agents] commands`, or the
    /// script an interpreter runs.
    fn agent(&self, cmd: &str, pid: u32) -> Option<String> {
        let known = |c: &str| is_agent(c) || self.settings.commands.iter().any(|x| x == c);
        if known(cmd) {
            return Some(cmd.to_owned());
        }
        if !is_interpreter(cmd) {
            return None;
        }
        args_of(pid)
            .and_then(|a| script_of(&a))
            .filter(|s| known(s))
    }

    /// The agent in a pane's own command (`claude --resume`, `cd api && codex`).
    fn agent_in(&self, cmd: &str) -> Option<String> {
        cmd.split(['&', ';', '|', '\n'])
            .map(log::program)
            .find(|p| is_agent(p) || self.settings.commands.contains(p))
    }

    fn now(&self) -> u64 {
        if self.now > 0 {
            self.now
        } else {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_millis() as u64)
        }
    }

    fn info(pane: &str) -> Request {
        m::PaneInfo {
            pane_id: pane.to_owned(),
        }
        .into()
    }

    /// Offers a state; returns the metadata write when it changes what the pane shows.
    fn propose(
        &mut self,
        pane: &str,
        state: &str,
        source: Source,
        evidence: String,
    ) -> Vec<Request> {
        let (now, hold) = (self.now(), self.settings.hold_ms);
        let Some(w) = self.panes.get_mut(pane) else {
            return Vec::new();
        };
        if source.tier() == 1 || (source.tier() == 2 && self.settings.process_tier) {
            w.tier12 = true;
        }
        if source.tier() == 1 {
            w.early = (w.agent_pid == 0).then_some(now);
        }
        let hold = if w.awaits_hook() { u64::MAX } else { hold };
        let before = w.tracker.current.clone();
        if !w.tracker.propose(state, source, now, hold) {
            // REQ-LOG-005: why an offer was not taken. A tier repeating itself every tick is
            // only trace; one held off by a higher tier is debug, with that tier's age.
            let (level, why) = match &before {
                Some(c) if source.tier() > c.source.tier() => (
                    log::Level::Debug,
                    format!(
                        "held by {} ({}), {:.1} s old",
                        c.source.as_str(),
                        c.state,
                        now.saturating_sub(c.at) as f64 / 1000.0
                    ),
                ),
                _ => (log::Level::Trace, "unchanged".to_owned()),
            };
            log::rec(level, "plugin.agents", "agent.propose")
                .pane(pane)
                .msg(format!("{} offered {state}: {why}", source.as_str()))
                .field("state", state)
                .field("source", source.as_str())
                .field("taken", false)
                .field("why", why)
                .field("evidence", evidence)
                .emit();
            return Vec::new();
        }
        log::debug("plugin.agents", "agent.propose")
            .pane(pane)
            .msg(format!("{} offered {state}: taken", source.as_str()))
            .field("state", state)
            .field("source", source.as_str())
            .field("taken", true)
            .field("evidence", evidence.clone())
            .emit();
        let from = before.as_ref().map(|c| c.state.clone());
        log::info("plugin.agents", "agent.state")
            .pane(pane)
            .msg(format!(
                "{} → {state} ({}): {evidence}",
                from.as_deref().unwrap_or("none"),
                source.as_str()
            ))
            .field("from", from)
            .field("to", state)
            .field("source", source.as_str())
            .field("evidence", evidence.clone())
            .field("agent", w.name.clone())
            .emit();
        w.evidence = evidence;
        let j = w.tracker.current.clone().unwrap();
        w.written
            .push_back((j.state.clone(), source.as_str(), j.since));
        while w.written.len() > 8 {
            w.written.pop_front();
        }
        let mut set: BTreeMap<String, String> = [
            ("agent.state", j.state.clone()),
            ("agent.source", source.as_str().to_owned()),
            ("agent.since", j.since.to_string()),
            ("agent.evidence", w.evidence.clone()),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v))
        .collect();
        if let Some(n) = &w.name {
            set.insert("agent.name".into(), n.clone());
        }
        vec![
            m::PaneSetMeta {
                pane_id: pane.to_owned(),
                set: Some(set),
                unset: None,
            }
            .into(),
        ]
    }

    /// Tier 2 (REQ-AGT-002): the foreground process's state and how long the pane was quiet.
    /// A terminal read after the silence is `blocked`; an event loop's wait is read off the
    /// screen once per silence (0.11.0).
    fn process_tier(&mut self, pane: &str) -> Vec<Request> {
        let now = self.now();
        let after = self.settings.blocked_after_ms;
        let Some(w) = self.panes.get(pane) else {
            return Vec::new();
        };
        let fg = w.fg_pid;
        let Some(p) = procfs::read(fg) else {
            return Vec::new();
        };
        let quiet = now.saturating_sub(w.last_output);
        let name = w.name.clone().unwrap_or_default();
        let wchan = if p.wchan.is_empty() { "?" } else { &p.wchan };
        let base = format!(
            "process: {name} (pid {fg}) {{}}: state {} in {wchan}, no output for {:.1}s",
            p.state,
            quiet as f64 / 1000.0
        );
        let say = |why: &str| base.replace("{}", why);
        let (state, evidence) = if p.state == 'R' || quiet < after {
            ("working", say("is running"))
        } else if procfs::tty_read(&p) {
            ("blocked", say("waits for input"))
        } else if procfs::event_wait(&p) {
            match &w.judged {
                Some((at, state, line)) if *at == w.last_output => {
                    let why = if *state == "blocked" {
                        "waits on a question"
                    } else {
                        "waits for a prompt"
                    };
                    (*state, format!("{}; screen: {line:?}", say(why)))
                }
                _ => {
                    let w = self.panes.get_mut(pane).unwrap();
                    if w.screen_for.is_some() {
                        return Vec::new();
                    }
                    w.screen_for = Some(Source::Process);
                    return vec![
                        m::ScrollbackRead {
                            pane_id: pane.to_owned(),
                            from_line: 0,
                            count: 500,
                        }
                        .into(),
                    ];
                }
            }
        } else {
            ("working", say("is busy"))
        };
        self.confirm(pane, state, Source::Process, evidence)
    }

    /// Offers a state; when it is already shown, rewrites `agent.evidence` every 5 s so
    /// `femux agent explain` tells the current story (REQ-AGT-002, 0.11.0).
    fn confirm(
        &mut self,
        pane: &str,
        state: &str,
        source: Source,
        evidence: String,
    ) -> Vec<Request> {
        let now = self.now();
        let Some(w) = self.panes.get_mut(pane) else {
            return Vec::new();
        };
        let shown = w
            .tracker
            .current
            .as_ref()
            .is_some_and(|c| c.state == state && c.source == source);
        if !shown {
            w.evidence_at = now;
            return self.propose(pane, state, source, evidence);
        }
        let out = self.propose(pane, state, source, evidence.clone());
        let w = self.panes.get_mut(pane).unwrap();
        if now.saturating_sub(w.evidence_at) < 5000 || w.evidence == evidence {
            return out;
        }
        w.evidence_at = now;
        w.evidence = evidence.clone();
        vec![
            m::PaneSetMeta {
                pane_id: pane.to_owned(),
                set: Some([("agent.evidence".to_owned(), evidence)].into()),
                unset: None,
            }
            .into(),
        ]
    }

    /// Tier 3 (REQ-AGT-003): output moving means working; a silence after a burst reads the
    /// screen's last line.
    fn heuristic_tier(&mut self, pane: &str) -> Vec<Request> {
        let now = self.now();
        let after = self.settings.blocked_after_ms;
        let Some(w) = self.panes.get_mut(pane) else {
            return Vec::new();
        };
        let quiet = now.saturating_sub(w.last_output);
        if w.tier12 {
            // A hook said `blocked` and no hook tells when the answer came: output well after
            // it means a look at the screen, where the question may be gone (0.12.0).
            let hold = self.settings.hold_ms;
            let answered = w.tracker.current.as_ref().is_some_and(|c| {
                c.source.tier() == 1
                    && c.state == "blocked"
                    && now.saturating_sub(c.at) >= hold
                    && w.last_output > c.at
            });
            if !answered
                || w.awaits_hook()
                || quiet >= after
                || now.saturating_sub(w.checked_at) < 1000
            {
                return Vec::new();
            }
            w.checked_at = now;
            w.screen_for = Some(Source::Hook);
            return vec![
                m::ScrollbackRead {
                    pane_id: pane.to_owned(),
                    from_line: 0,
                    count: 500,
                }
                .into(),
            ];
        }
        if quiet < after {
            w.burst = true;
            let e = format!("heuristic: output {:.1}s ago", quiet as f64 / 1000.0);
            return self.propose(pane, "working", Source::Heuristic, e);
        }
        if !w.burst {
            return Vec::new();
        }
        w.burst = false;
        w.screen_for = Some(Source::Heuristic);
        vec![
            m::ScrollbackRead {
                pane_id: pane.to_owned(),
                from_line: 0,
                count: 500,
            }
            .into(),
        ]
    }

    fn on_screen(&mut self, pane: &str, lines: &[Vec<m::Cell>]) -> Vec<Request> {
        let asked = self.panes.get_mut(pane).and_then(|w| w.screen_for.take());
        if asked == Some(Source::Process) {
            // Tier 2's reading, kept for the rest of this silence.
            let (state, line) = judge_screen(&screen_rows(lines));
            if let Some(w) = self.panes.get_mut(pane) {
                w.judged = Some((w.last_output, state, line));
            }
            return self.process_tier(pane);
        }
        let quiet = self
            .panes
            .get(pane)
            .map_or(0, |w| self.now().saturating_sub(w.last_output));
        let (state, line) = judge_screen(&screen_rows(lines));
        if asked == Some(Source::Hook) {
            if state == "blocked" {
                return Vec::new();
            }
            let e = "heuristic: output resumed and the question is off the screen".to_owned();
            return self.propose(pane, "working", Source::Heuristic, e);
        }
        let evidence = format!(
            "heuristic: silent for {:.1}s after output; screen: {line:?}",
            quiet as f64 / 1000.0
        );
        self.propose(pane, state, Source::Heuristic, evidence)
    }

    fn on_info(&mut self, i: &m::PaneInfoOk) -> Vec<Request> {
        let agent = self.agent(&i.fg_cmd, i.fg_pid);
        let direct = i.cmd.as_deref().and_then(|c| self.agent_in(c));
        let since = i.meta.get("agent.since").and_then(|s| s.parse().ok());
        // What an agent of before the restart left behind says nothing about this process.
        let stale = i.meta.contains_key("agent.state")
            && since.map_or(i.restored, |s: u64| s < self.started);
        let w = self.panes.entry(i.id.clone()).or_default();
        w.asking = false;
        w.shell_pid = i.pid;
        w.fg_pid = i.fg_pid;
        w.direct = direct;
        if w.last_output != i.last_output && w.screen_for == Some(Source::Process) {
            // New output: a screen read still outstanding is about an old silence.
            w.screen_for = None;
        }
        w.last_output = i.last_output;
        w.tracker.observe(i.last_output, i.fg_pid);
        let own = i.fg_pid == i.pid;
        if let Some(n) = i.meta.get("agent.name").filter(|_| !stale) {
            w.name = Some(n.clone());
        } else if agent.is_some() {
            w.name = agent.clone();
        } else if own && w.direct.is_some() {
            w.name = w.direct.clone();
        }
        let mut out = Vec::new();
        if stale {
            out.push(forget(&i.id, FORGET));
            let running = i
                .meta
                .get("agent.state")
                .is_some_and(|s| s != "idle" && s != "exited");
            if i.restored && running && i.meta.contains_key("agent.session") {
                // `femux agent resume --all` starts what the restart cut off, and only that.
                out.push(set(&i.id, "agent.interrupted", "1"));
            }
        }
        if w.name.is_none() || w.fg_pid == 0 || (own && agent.is_none() && w.direct.is_none()) {
            return out;
        }
        if !own {
            w.agent_pid = w.fg_pid;
        }
        // A shell that waits for the agent it runs (fish does not exec a last command) says
        // nothing by its own state.
        let shell_waits = own && agent.is_none();
        out.extend(if self.settings.process_tier && !shell_waits {
            self.process_tier(&i.id)
        } else {
            self.heuristic_tier(&i.id)
        });
        out
    }

    /// The pane's process changed (REQ-AGT-002): an agent started, or the shell is back.
    fn on_fg(&mut self, f: &m::PaneFgChanged) -> Vec<Request> {
        let now = self.now();
        let agent = self.agent(&f.cmd, f.pid);
        let w = self.panes.entry(f.pane_id.clone()).or_default();
        let new = w.fg_pid != f.pid || w.name.is_none();
        w.fg_pid = f.pid;
        w.tracker.observe(w.last_output, f.pid);
        if let Some(name) = agent {
            if !new {
                return vec![Agents::info(&f.pane_id)];
            }
            let e = format!("process: {name} (pid {}) started", f.pid);
            w.name = Some(name);
            w.agent_pid = f.pid;
            w.exited_at = None;
            if w.early
                .take()
                .is_some_and(|at| now.saturating_sub(at) < EARLY_MS)
            {
                // It has already said how it is.
                return vec![Agents::info(&f.pane_id)];
            }
            w.tier12 = false;
            w.burst = false;
            w.tracker.release();
            let mut out = self.propose(&f.pane_id, "working", Source::Process, e);
            if let Some(w) = self.panes.get_mut(&f.pane_id)
                && !self.settings.process_tier
            {
                // Tier 2 has no more to say here; tier 3 goes on from the first output.
                w.tracker.release();
            }
            out.push(Agents::info(&f.pane_id));
            return out;
        }
        if w.shell_pid != 0 && f.pid == w.shell_pid && w.direct.is_none() {
            if w.name.is_some() && w.agent_pid != 0 {
                w.agent_pid = 0;
                w.exited_at = Some(now);
                w.tracker.release();
                let e = format!(
                    "process: the shell (pid {}) is in the foreground again",
                    f.pid
                );
                return self.propose(&f.pane_id, "exited", Source::Process, e);
            }
            return Vec::new();
        }
        vec![Agents::info(&f.pane_id)]
    }

    /// Tier 1 from hooks (`femux pane set agent.state=…`, `femux integration hook`).
    fn on_meta(&mut self, c: &m::PaneMetaChanged) -> Vec<Request> {
        let Some(state) = c.set.get("agent.state") else {
            return Vec::new();
        };
        let source = c
            .set
            .get("agent.source")
            .and_then(|s| Source::parse(s))
            .unwrap_or(Source::Hook);
        let w = self.panes.entry(c.pane_id.clone()).or_default();
        let since = c.set.get("agent.since").and_then(|s| s.parse().ok());
        if w.written
            .iter()
            .any(|(st, src, at)| st == state && *src == source.as_str() && Some(*at) == since)
        {
            return Vec::new(); // our own write coming back
        }
        if let Some(n) = c.set.get("agent.name") {
            w.name = Some(n.clone());
        }
        if !valid_state(state) {
            return Vec::new();
        }
        let who = c
            .set
            .get("agent.name")
            .map_or(String::new(), |n| format!(" by {n}"));
        self.propose(
            &c.pane_id,
            state,
            source,
            format!("{}: set{who}", source.as_str()),
        )
    }
}

impl DaemonPlugin for Agents {
    fn name(&self) -> &'static str {
        "agents"
    }

    fn start(&mut self) -> Vec<Request> {
        if !self.settings.enabled {
            return Vec::new();
        }
        self.started = self.now();
        vec![m::SessionList {}.into()]
    }

    fn on_event(&mut self, ev: &Event) -> Vec<Request> {
        if let Event::ConfigReloaded(_) = ev {
            let process = self.settings.process_tier;
            self.settings = Settings {
                process_tier: process,
                tick: self.settings.tick,
                ..Settings::load()
            };
        }
        if !self.settings.enabled {
            return Vec::new();
        }
        match ev {
            Event::PaneSpawned(p) => {
                self.panes.insert(p.pane_id.clone(), Watch::default());
                vec![Agents::info(&p.pane_id)]
            }
            Event::PaneExited(p) => {
                self.panes.remove(&p.pane_id);
                Vec::new()
            }
            Event::PaneFgChanged(f) => self.on_fg(f),
            Event::PaneMetaChanged(c) => self.on_meta(c),
            // REQ-AGT-001: OSC 9;4 0 → idle, 1–3 → working.
            Event::PaneProgress(p) => {
                self.panes.entry(p.pane_id.clone()).or_default();
                let state = match p.state {
                    0 => "idle",
                    1..=3 => "working",
                    _ => return Vec::new(),
                };
                let e = format!("osc: OSC 9;4 state {}", p.state);
                self.propose(&p.pane_id, state, Source::Osc, e)
            }
            // REQ-AGT-001: OSC 7777;state=<s>.
            Event::PaneReport(r) => {
                self.panes.entry(r.pane_id.clone()).or_default();
                match r.data.strip_prefix("state=") {
                    Some(s) if valid_state(s) => {
                        let e = format!("osc: OSC 7777 {}", r.data);
                        self.propose(&r.pane_id, s, Source::Osc, e)
                    }
                    _ => Vec::new(),
                }
            }
            _ => Vec::new(),
        }
    }

    fn tick_every(&self) -> Option<Duration> {
        Some(self.settings.tick)
    }

    fn tick(&mut self, now_ms: u64) -> Vec<Request> {
        if !self.settings.enabled {
            return Vec::new();
        }
        self.now = now_ms;
        let mut out = Vec::new();
        let ids: Vec<String> = self.panes.keys().cloned().collect();
        for id in ids {
            let w = self.panes.get_mut(&id).unwrap();
            if let Some(at) = w.exited_at
                && now_ms.saturating_sub(at) >= EXITED_FOR_MS
            {
                w.exited_at = None;
                w.name = None;
                w.tier12 = false;
                w.burst = false;
                let e = "process: the agent exited".to_owned();
                out.extend(self.propose(&id, "idle", Source::Process, e));
                // The next command in this pane is not this agent.
                out.push(forget(&id, &["agent.name"]));
                continue;
            }
            if w.name.is_some() && !w.asking {
                w.asking = true;
                out.push(Agents::info(&id));
            }
        }
        self.now = 0;
        out
    }

    fn on_response(&mut self, req: &Request, resp: &Response) -> Vec<Request> {
        match (req, resp) {
            (_, Response::SessionList(l)) => l
                .sessions
                .iter()
                .map(|s| {
                    m::SessionTabs {
                        name: s.name.clone(),
                    }
                    .into()
                })
                .collect(),
            (_, Response::SessionTabs(t)) => {
                let mut out = Vec::new();
                for tab in &t.tabs {
                    let mut ids = Vec::new();
                    collect(&tab.tree, &mut ids);
                    ids.extend(tab.floats.iter().map(|f| f.id.clone()));
                    for id in ids {
                        self.panes.entry(id.clone()).or_default();
                        out.push(Agents::info(&id));
                    }
                }
                out
            }
            (_, Response::PaneInfo(i)) => self.on_info(i),
            (Request::ScrollbackRead(r), Response::ScrollbackRead(s)) => {
                self.on_screen(&r.pane_id, &s.lines)
            }
            _ => Vec::new(),
        }
    }
}

/// What an agent's pane carries besides `agent.session`, which outlives it.
const FORGET: &[&str] = &[
    "agent.state",
    "agent.source",
    "agent.since",
    "agent.evidence",
    "agent.name",
];

fn set(pane: &str, key: &str, value: &str) -> Request {
    m::PaneSetMeta {
        pane_id: pane.to_owned(),
        set: Some([(key.to_owned(), value.to_owned())].into()),
        unset: None,
    }
    .into()
}

fn forget(pane: &str, keys: &[&str]) -> Request {
    m::PaneSetMeta {
        pane_id: pane.to_owned(),
        set: None,
        unset: Some(keys.iter().map(|k| (*k).to_owned()).collect()),
    }
    .into()
}

fn collect(n: &m::LayoutNode, out: &mut Vec<String>) {
    match n {
        m::LayoutNode::PaneNode(p) => out.push(p.id.clone()),
        m::LayoutNode::SplitNode(s) => s.children.iter().for_each(|c| collect(c, out)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agt_003_only_an_open_question_is_a_question() {
        let is = |t: &str| judge_screen(&rows(t)).0;
        assert_eq!(is("Run docker compose up -d db? (y/n)"), "blocked");
        assert_eq!(is("Add a.rs to the chat? (Y)es/(N)o [Yes]:"), "blocked");
        assert_eq!(is("Allow? [y/N]\n  esc to cancel"), "blocked");
        assert_eq!(is("Proceed? (y/n) y\nall-done"), "done");
        assert_eq!(is("Done. Want me to open a PR?"), "done");
        assert_eq!(is("❯ 1. Yes\n  2. No\n\nEsc to cancel"), "blocked");
        assert!(is_agent("claude") && is_agent("omp") && !is_agent("vim"));
    }

    #[test]
    fn agt_002_agents_are_found_behind_interpreters_and_in_commands() {
        assert_eq!(
            script_of("node --no-warnings /opt/homebrew/bin/gemini -p x").as_deref(),
            Some("gemini")
        );
        assert_eq!(script_of("node"), None);
        assert!(is_interpreter("node") && is_interpreter("Python") && !is_interpreter("vim"));
        let a = Agents::new(Settings {
            commands: vec!["my-claude".into()],
            ..Settings::from_config(&femux_config::Config::default())
        });
        assert_eq!(a.agent_in("cd api && codex").as_deref(), Some("codex"));
        assert_eq!(a.agent_in("X=1 /opt/claude -c").as_deref(), Some("claude"));
        assert_eq!(a.agent_in("my-claude").as_deref(), Some("my-claude"));
        assert_eq!(a.agent_in("vim claude"), None);
    }

    #[test]
    fn agt_001_a_state_reported_before_the_process_is_noticed_stands() {
        let mut a = Agents::new(Settings {
            process_tier: false,
            ..Settings::from_config(&femux_config::Config::default())
        });
        a.now = 10_000;
        let fg = m::PaneFgChanged {
            seq: 0,
            ts: 0,
            pane_id: "p".into(),
            cmd: "claude".into(),
            pid: 42,
        };
        a.panes.entry("p".into()).or_default();
        a.propose("p", "blocked", Source::Hook, String::new());
        a.now = 10_300;
        a.on_fg(&fg);
        let now = |a: &Agents| {
            let c = a.panes["p"].tracker.current.clone().unwrap();
            (c.state, c.source)
        };
        assert_eq!(now(&a), ("blocked".to_owned(), Source::Hook));
        assert!(a.panes["p"].tier12);
        // One left over from long before is not the new process's.
        a.panes.clear();
        a.panes.entry("p".into()).or_default();
        a.propose("p", "done", Source::Hook, String::new());
        a.now = 20_000;
        a.on_fg(&fg);
        assert_eq!(now(&a), ("working".to_owned(), Source::Process));
    }

    fn rows(s: &str) -> Vec<String> {
        s.lines().map(str::to_owned).collect()
    }

    /// REQ-AGT-002 (0.11.0): an agent idle at its prompt is done; one showing a permission
    /// prompt is blocked.
    #[test]
    fn agt_002_the_screen_tells_an_idle_agent_from_a_waiting_one() {
        // Claude Code idle after answering (the screenshot of 2026-10-14).
        let idle = rows(
            "● Why did the terminal multiplexer break up with the shell?\n\n  It needed some space.\n\n* Baked for 2s · done 3:16 PM\n\n────────────\n❯\n────────────\n  femux   gitbutler/workspace*   Fable 5.1\n  ▸▸ auto mode on (shift+tab to cycle) · ← for agents\n",
        );
        let (state, line) = judge_screen(&idle);
        assert_eq!(state, "done");
        assert!(line.contains("auto mode"), "{line}");
        // A numbered list in an answer, and a question to the user, are not prompts.
        let answer =
            rows("Here is the plan:\n1. Fix the parser\n2. Add tests\nWant me to start?\n❯ \n");
        assert_eq!(judge_screen(&answer).0, "done");
        // A permission prompt: a choice with one selected.
        let ask = rows(
            "Bash command\n  rm -rf target\nDo you want to proceed?\n❯ 1. Yes\n  2. Yes, and don't ask again\n  3. No, and tell Claude what to do differently (esc)\n",
        );
        assert_eq!(judge_screen(&ask), ("blocked", "❯ 1. Yes".to_owned()));
        assert_eq!(
            judge_screen(&rows("Overwrite? [y/N]\nContinue? (y/n)")).0,
            "blocked"
        );
        assert!(selected_choice("› 2. No") && selected_choice("  > 10. Other"));
        assert!(!selected_choice("1. Yes") && !selected_choice("❯") && !selected_choice("> 1.5"));
        assert_eq!(judge_screen(&[]).0, "done");
    }
}
