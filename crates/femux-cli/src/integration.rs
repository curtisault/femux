//! `femux integration install|uninstall <agent>` (REQ-AGT-005): writes the agent's hook
//! configuration so its events call the tier-1 command `femux integration hook <agent>`,
//! which sets `agent.state` (REQ-AGT-001) on the pane the agent runs in. `uninstall` removes
//! exactly what `install` wrote.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

pub const AGENTS: &[&str] = &["claude-code", "codex", "opencode", "cursor", "omp"];

/// The marker every written hook carries, so uninstall can find it.
const MARK: &str = "femux integration hook";

fn home() -> PathBuf {
    crate::config::home()
}

/// Codex's directory: `$CODEX_HOME`, else `~/.codex`.
fn codex_home() -> PathBuf {
    std::env::var_os("CODEX_HOME")
        .filter(|v| !v.is_empty())
        .map_or_else(|| home().join(".codex"), PathBuf::from)
}

/// omp's agent directory: `$PI_CODING_AGENT_DIR`, else `~/.omp/agent`.
fn omp_home() -> PathBuf {
    std::env::var_os("PI_CODING_AGENT_DIR")
        .filter(|v| !v.is_empty())
        .map_or_else(|| home().join(".omp/agent"), PathBuf::from)
}

/// The files each agent keeps its hooks in; the first is the one `install` reports.
pub fn hook_files(agent: &str) -> Result<Vec<PathBuf>, String> {
    Ok(match agent {
        "claude-code" => vec![home().join(".claude/settings.json")],
        "codex" => vec![
            codex_home().join("hooks.json"),
            codex_home().join("config.toml"),
        ],
        "opencode" => {
            let dir = crate::config::config_dir()
                .parent()
                .unwrap_or(&home())
                .join("opencode");
            // OpenCode reads `plugins/`; up to 0.11 femux wrote `plugin/`.
            vec![dir.join("plugins/femux.js"), dir.join("plugin/femux.js")]
        }
        "cursor" => vec![home().join(".cursor/hooks.json")],
        "omp" => vec![omp_home().join("extensions/femux.ts")],
        _ => {
            return Err(format!(
                "unknown agent {agent:?}; one of {}",
                AGENTS.join(", ")
            ));
        }
    })
}

fn parse(p: &Path, text: &str) -> Result<Value, String> {
    if text.trim().is_empty() {
        return Ok(json!({}));
    }
    serde_json::from_str(text).map_err(|e| format!("{}: {e}", p.display()))
}

fn write(p: &Path, text: &str) -> Result<(), String> {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    std::fs::write(p, text).map_err(|e| format!("{}: {e}", p.display()))
}

/// Claude Code: `hooks.<Event>[].hooks[]` command entries (settings.json).
const CLAUDE_EVENTS: &[&str] = &[
    "SessionStart",
    "UserPromptSubmit",
    "PermissionRequest",
    "PostToolUse",
    "PostToolUseFailure",
    "Notification",
    "Interrupt",
    "Stop",
    "StopFailure",
    "SessionEnd",
];

/// Codex: the same shape in `hooks.json`.
const CODEX_EVENTS: &[&str] = &[
    "SessionStart",
    "UserPromptSubmit",
    "PermissionRequest",
    "PostToolUse",
    "Interrupt",
    "Stop",
    "SessionEnd",
];

/// Adds one entry per event, first dropping femux's own (of this or an older version).
fn events_install(settings: Value, agent: &str, events: &[&str]) -> Value {
    let mut settings = claude_uninstall(settings);
    if !settings.is_object() {
        settings = json!({});
    }
    let mut hooks = Value::Object(settings["hooks"].as_object().cloned().unwrap_or_default());
    for ev in events {
        // Codex allows these two at most 3 s; no hook here takes a tenth of that.
        let timeout = if ["SessionEnd", "Interrupt"].contains(ev) {
            1
        } else {
            5
        };
        let entry = json!({"hooks": [
            {"type": "command", "command": format!("{MARK} {agent}"), "timeout": timeout}
        ]});
        let mut list = hooks[*ev].as_array().cloned().unwrap_or_default();
        list.push(entry);
        hooks[*ev] = Value::Array(list);
    }
    settings["hooks"] = hooks;
    settings
}

fn claude_install(settings: Value) -> Value {
    events_install(settings, "claude-code", CLAUDE_EVENTS)
}

fn claude_uninstall(mut settings: Value) -> Value {
    if let Some(hooks) = settings.get_mut("hooks").and_then(Value::as_object_mut) {
        for (_, list) in hooks.iter_mut() {
            if let Some(arr) = list.as_array_mut() {
                arr.retain(|e| !has_mark(e));
            }
        }
        hooks.retain(|_, v| v.as_array().is_some_and(|a| !a.is_empty()));
    }
    settings
}

fn has_mark(v: &Value) -> bool {
    v.to_string().contains(MARK)
}

/// Cursor: `hooks.json` with `hooks.<event>[].command`.
fn cursor_install(mut v: Value) -> Value {
    if !v.is_object() {
        v = json!({});
    }
    v["version"] = json!(1);
    let mut hooks = v["hooks"].as_object().cloned().unwrap_or_default();
    for (ev, state) in [
        ("beforeSubmitPrompt", "working"),
        ("stop", "done"),
        ("afterFileEdit", "working"),
    ] {
        let mut list: Vec<Value> = hooks
            .get(ev)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter(|e| !has_mark(e))
            .collect();
        list.push(json!({"command": format!("{MARK} cursor {state}")}));
        hooks.insert(ev.to_owned(), Value::Array(list));
    }
    v["hooks"] = Value::Object(hooks);
    v
}

const SAVED: &str = "# femux saved: ";

fn is_notify(l: &str) -> bool {
    let t = l.trim_start();
    t.starts_with("notify ") || t.starts_with("notify=")
}

/// Codex: the single top-level `notify = [...]` line in config.toml. A user's own `notify`
/// is kept as a `# femux saved:` comment and restored by uninstall, since TOML allows one.
fn codex_install(text: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for l in codex_strip(text) {
        if is_notify(&l) && !l.contains(MARK) {
            out.push(format!("{SAVED}{l}"));
        } else {
            out.push(l);
        }
    }
    let line = format!("notify = [\"femux\", \"integration\", \"hook\", \"codex\"] # {MARK}");
    // Top-level keys must come before the first table header.
    let at = out
        .iter()
        .position(|l| l.trim_start().starts_with('['))
        .unwrap_or(out.len());
    out.insert(at, line);
    out.join("\n") + "\n"
}

/// Removes femux's line and restores a saved `notify`.
fn codex_strip(text: &str) -> Vec<String> {
    text.lines()
        .filter(|l| !(is_notify(l) && l.contains(MARK)))
        .map(|l| l.strip_prefix(SAVED).unwrap_or(l).to_owned())
        .collect()
}

/// OpenCode: a plugin file that forwards events.
fn opencode_plugin() -> String {
    format!(
        r#"// {MARK}: forwards OpenCode events to femux (REQ-AGT-001).
export const FemuxPlugin = async ({{ $ }}) => ({{
  event: async ({{ event }}) => {{
    const states = {{
      "session.idle": "done",
      "message.updated": "working",
      "permission.updated": "blocked",
      "session.error": "error",
    }};
    const state = states[event.type];
    if (state) await $`femux integration hook opencode ${{state}}`.quiet().nothrow();
  }},
}});
"#
    )
}

/// omp: an extension that sends its events under Claude Code's names, one at a time so they
/// arrive in order. Only the session the user sees counts, not subagents or an omp that omp runs.
fn omp_extension() -> String {
    format!("// {MARK}: forwards omp events to femux (REQ-AGT-005).\n{OMP_EXTENSION}")
}

const OMP_EXTENSION: &str = r#"// @ts-nocheck
import { spawn } from "node:child_process";

export default function (pi) {
  if (!process.env.FEMUX_PANE || process.env.OMPCODE === "1") return;
  let queue = Promise.resolve();
  const send = (payload) =>
    new Promise((done) => {
      try {
        const child = spawn("femux", ["integration", "hook", "omp"], {
          stdio: ["pipe", "ignore", "ignore"],
          timeout: 5000,
        });
        child.on("error", done);
        child.on("exit", done);
        child.stdin.on("error", () => {});
        child.stdin.end(payload);
      } catch {
        done();
      }
    });
  const tell = (name, ctx) => {
    if (ctx?.hasUI !== true || (ctx.agent?.kind ?? "main") !== "main") return;
    const session_id = ctx.sessionManager?.getSessionId?.() ?? "";
    const payload = JSON.stringify({ hook_event_name: name, session_id });
    queue = queue.then(() => send(payload));
  };
  const start = (_event, ctx) =>
    tell(ctx?.isIdle?.() === false ? "UserPromptSubmit" : "SessionStart", ctx);
  pi.on("session_start", start);
  pi.on("session_switch", start);
  pi.on("agent_start", (_event, ctx) => tell("UserPromptSubmit", ctx));
  pi.on("tool_approval_requested", (_event, ctx) => tell("PermissionRequest", ctx));
  pi.on("tool_approval_resolved", (_event, ctx) => tell("PostToolUse", ctx));
  // `ask` is the tool with which omp puts a question to the user.
  pi.on("tool_execution_start", (event, ctx) => {
    if (event.toolName === "ask") tell("PermissionRequest", ctx);
  });
  pi.on("tool_execution_end", (event, ctx) => {
    if (event.toolName === "ask") tell("PostToolUse", ctx);
  });
  pi.on("agent_end", (event, ctx) => {
    if (event.willContinue) return;
    const last = (event.messages ?? []).findLast((m) => m.role === "assistant");
    const ends = { aborted: "Interrupt", error: "StopFailure" };
    tell(ends[last?.stopReason] ?? "Stop", ctx);
  });
}
"#;

/// A hook file's content with femux's hooks in it, or without them (`on` false); empty for a
/// file that should not exist.
fn content(agent: &str, p: &Path, text: &str, on: bool) -> Result<String, String> {
    let pretty = |v: Value| serde_json::to_string_pretty(&v).unwrap() + "\n";
    let toml = p.extension().is_some_and(|e| e == "toml");
    // Nothing to take out: leave the file as it is, byte for byte.
    if !on && !text.contains(MARK) {
        return Ok(text.to_owned());
    }
    Ok(match agent {
        "claude-code" if on => pretty(claude_install(parse(p, text)?)),
        "cursor" if on => pretty(cursor_install(parse(p, text)?)),
        "codex" if on && toml => codex_install(text),
        "codex" if on => pretty(events_install(parse(p, text)?, "codex", CODEX_EVENTS)),
        "opencode" if on && p.parent().is_some_and(|d| d.ends_with("plugins")) => opencode_plugin(),
        "omp" if on => omp_extension(),
        "opencode" | "omp" => String::new(),
        "codex" if toml => {
            let out = codex_strip(text).join("\n");
            if out.is_empty() { out } else { out + "\n" }
        }
        _ => pretty(claude_uninstall(parse(p, text)?)),
    })
}

/// Rewrites the agent's hook files; returns the main one.
fn apply(agent: &str, on: bool) -> Result<PathBuf, String> {
    let files = hook_files(agent)?;
    let mut plan = Vec::new();
    // Everything is parsed before anything is written.
    for p in &files {
        let old = match std::fs::read_to_string(p) {
            Ok(t) => Some(t),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(format!("{}: {e}", p.display())),
        };
        let new = content(agent, p, old.as_deref().unwrap_or(""), on)?;
        plan.push((p, old, new));
    }
    for (p, old, new) in plan {
        match old {
            // An empty result is femux's own file: the OpenCode plugin or the omp extension.
            Some(o)
                if new.is_empty() && o.contains(MARK) && ["opencode", "omp"].contains(&agent) =>
            {
                std::fs::remove_file(p).map_err(|e| format!("{}: {e}", p.display()))?;
            }
            None if new.is_empty() => {}
            Some(o) if o == new => {}
            _ => write(p, &new)?,
        }
    }
    Ok(files[0].clone())
}

/// Installs the hooks; returns the file written.
pub fn install(agent: &str) -> Result<PathBuf, String> {
    apply(agent, true)
}

/// Removes what `install` wrote; returns the file touched.
pub fn uninstall(agent: &str) -> Result<PathBuf, String> {
    apply(agent, false)
}

/// `femux integration status`: `installed`, `outdated` (hooks of another femux version, to
/// install again) or `not installed`.
pub fn status(agent: &str) -> Result<&'static str, String> {
    let (mut any, mut same) = (false, true);
    for p in hook_files(agent)? {
        let old = std::fs::read_to_string(&p).unwrap_or_default();
        any |= old.contains(MARK);
        same &= content(agent, &p, &old, true).is_ok_and(|new| new == old);
    }
    Ok(match (any, same) {
        (false, _) => "not installed",
        (true, true) => "installed",
        (true, false) => "outdated",
    })
}

/// What one hook call tells: the state, if it changes, and the agent's own session id, with
/// which it can be resumed.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Told {
    pub state: Option<&'static str>,
    pub session: Option<String>,
}

/// Reads a hook invocation: an explicit `state` argument, an event (JSON on stdin with
/// `hook_event_name`), or a Codex notification (JSON argument with `type`).
pub fn told(agent: &str, arg: Option<&str>, stdin: &str) -> Told {
    let fixed = |s: &str| -> Option<&'static str> {
        ["idle", "working", "blocked", "done", "error", "exited"]
            .into_iter()
            .find(|x| *x == s)
    };
    if let Some(a) = arg.filter(|a| !a.starts_with('{')) {
        return Told {
            state: fixed(a),
            session: None,
        };
    }
    let v: Value = arg
        .and_then(|a| serde_json::from_str(a).ok())
        .or_else(|| serde_json::from_str(stdin).ok())
        .unwrap_or(Value::Null);
    let s = |k: &str| v[k].as_str().unwrap_or_default();
    // Letters, digits, `-` and `_` only: the id ends up in a command line.
    let id = s("session_id");
    let session = (!id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
    .then(|| id.to_owned());
    // A subagent's turn is not the agent's: only what it does in between counts.
    let sub = v["agent_id"].is_string();
    let state = match s("hook_event_name") {
        // Compaction restarts the session in the middle of a turn.
        "SessionStart" if s("source") != "compact" && !sub => Some("idle"),
        "UserPromptSubmit" | "PreToolUse" | "PostToolUse" | "PostToolUseFailure" => Some("working"),
        "PermissionRequest" => Some("blocked"),
        "Notification" => match s("notification_type") {
            "permission_prompt" | "elicitation_dialog" | "elicitation_url_dialog" => {
                Some("blocked")
            }
            "elicitation_complete" | "elicitation_response" => Some("working"),
            // Before notifications had types.
            "" if s("message").contains("permission") => Some("blocked"),
            _ => None,
        },
        "Stop" if !sub => Some("done"),
        "StopFailure" if !sub => Some("error"),
        // The user did this, so there is nothing to tell them.
        "Interrupt" if !sub => Some("idle"),
        "SessionEnd" if !["clear", "resume"].contains(&s("reason")) => Some("exited"),
        _ if agent == "codex" && s("type") == "agent-turn-complete" => Some("done"),
        _ => None,
    };
    Told { state, session }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claude_hooks_install_idempotently_and_uninstall_cleanly() {
        let base = json!({"model": "opus", "hooks": {"Stop": [{"hooks": [{"type": "command", "command": "say done"}]}]}});
        let once = claude_install(base.clone());
        let twice = claude_install(once.clone());
        assert_eq!(once, twice);
        assert_eq!(twice["hooks"]["Stop"].as_array().unwrap().len(), 2);
        assert!(
            twice["hooks"]["UserPromptSubmit"]
                .to_string()
                .contains(MARK)
        );
        let gone = claude_uninstall(twice);
        assert_eq!(gone, base);
    }

    #[test]
    fn codex_notify_line_goes_before_tables() {
        let t = codex_install("model = \"o3\"\n\n[profiles.x]\na = 1\n");
        assert_eq!(
            t.lines().nth(2).unwrap(),
            "notify = [\"femux\", \"integration\", \"hook\", \"codex\"] # femux integration hook"
        );
        let again = codex_install(&t);
        assert_eq!(again.matches("notify").count(), 1);
        assert!(!codex_strip(&again).join("\n").contains("femux"));
        // A user's own notify is saved, never duplicated, and restored by uninstall.
        let own = "model = \"o3\"\nnotify = [\"my-notifier\"]\n";
        let t = codex_install(own);
        let active: Vec<&str> = t.lines().filter(|l| is_notify(l)).collect();
        assert_eq!(active.len(), 1, "{t}");
        assert!(active[0].contains("femux"));
        assert!(t.contains("# femux saved: notify = [\"my-notifier\"]"));
        assert_eq!(codex_strip(&t).join("\n") + "\n", own);
    }

    /// REQ-AGT-005 (0.12.0): what each documented event means.
    #[test]
    fn agt_005_states_derive_from_events() {
        let claude = |j: &str| told("claude-code", None, j).state;
        let ev = |e: &str| claude(&format!(r#"{{"hook_event_name":"{e}"}}"#));
        for (e, want) in [
            ("SessionStart", Some("idle")),
            ("UserPromptSubmit", Some("working")),
            ("PermissionRequest", Some("blocked")),
            ("PostToolUse", Some("working")),
            ("Stop", Some("done")),
            ("StopFailure", Some("error")),
            ("Interrupt", Some("idle")),
            ("SessionEnd", Some("exited")),
            ("SubagentStop", None),
            ("Notification", None),
        ] {
            assert_eq!(ev(e), want, "{e}");
        }
        let note = |t: &str| {
            claude(&format!(
                r#"{{"hook_event_name":"Notification","notification_type":"{t}"}}"#
            ))
        };
        assert_eq!(note("permission_prompt"), Some("blocked"));
        assert_eq!(note("elicitation_dialog"), Some("blocked"));
        assert_eq!(note("idle_prompt"), None);
        assert_eq!(note("auth_success"), None);
        assert_eq!(
            claude(
                r#"{"hook_event_name":"Notification","message":"Claude needs your permission to use Bash"}"#
            ),
            Some("blocked")
        );
        assert_eq!(claude(r#"{"hook_event_name":"Stop","agent_id":"a"}"#), None);
        assert_eq!(
            claude(r#"{"hook_event_name":"SessionStart","source":"compact"}"#),
            None
        );
        assert_eq!(
            told("codex", Some(r#"{"type":"agent-turn-complete"}"#), "").state,
            Some("done")
        );
        assert_eq!(told("cursor", Some("working"), "").state, Some("working"));
        assert_eq!(told("cursor", Some("bogus"), "").state, None);
        // The id goes into a command line later: anything odd is dropped.
        let id = |s: &str| told("codex", None, &format!(r#"{{"session_id":"{s}"}}"#)).session;
        assert_eq!(id("bb1678a7-0416").as_deref(), Some("bb1678a7-0416"));
        assert_eq!(id("x; rm -rf ~"), None);
    }

    /// Hooks an older femux wrote are replaced, and a user's own stay.
    #[test]
    fn agt_005_old_hooks_are_outdated_and_replaced() {
        let p = Path::new("settings.json");
        let old = r#"{"hooks":{"SubagentStop":[{"hooks":[{"type":"command","command":"femux integration hook claude-code"}]}],"Stop":[{"hooks":[{"type":"command","command":"say done"}]}]}}"#;
        let new = content("claude-code", p, old, true).unwrap();
        assert!(
            !new.contains("SubagentStop") && new.contains("say done"),
            "{new}"
        );
        assert_eq!(content("claude-code", p, &new, true).unwrap(), new);
        let off = content("claude-code", p, &new, false).unwrap();
        assert!(!off.contains("femux") && off.contains("say done"), "{off}");
        // Files without femux's hooks are not even reformatted.
        assert_eq!(content("claude-code", p, "{ }", false).unwrap(), "{ }");
        let codex = content("codex", Path::new("hooks.json"), "", true).unwrap();
        assert!(codex.contains("PermissionRequest") && codex.contains("hook codex"));
    }
}
