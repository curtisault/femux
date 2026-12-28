# Backlog

Features worth adding later. Nothing here is a requirement: `spec/SPEC.md` is the source of truth,
and an item is only built once it has a requirement ID there. Remove an item when it moves to the
spec.

## From Rex

Collected 2026-12-28 by comparing the Rex CLI with femux 0.12.0.

### Scripts and agents drive femux without workarounds

Suggested as one release.

- [ ] **Run and wait.** One command opens a pane, runs a command, waits and exits with its status.
  - Rex: `rex run --wait -- cargo test`
  - Today: `tab new` or `pane split`, then `pane wait --exit`, which prints the code.
- [ ] **Event stream.** Print daemon events as they happen, as JSON lines with `--json`.
  - Rex: `rex events --json`
  - Today: `events.subscribe` is in the protocol; no CLI command uses it directly.
- [ ] **Split options.** Set the new pane's size and label, and leave focus where it is.
  - Rex: `--ratio 30`, `--label Logs`, `--focus=false`
  - Today: `pane split` has none of these; `layout.split` already accepts `ratio`.
- [ ] **Agent guide.** Teach an agent to drive femux, and tell it which pane it is in at startup.
  - Rex: `rex skill show` and a session-start hook
  - Today: `integration install` only sets up the state hooks.

### Small additions

Suggested as a patch release.

- [ ] **Clear terminal.** An action to bind to a key, and a `pane` subcommand.
  - Today: `scrollback.clear` is in the protocol, with no default key or `pane` subcommand.
- [ ] **Previous session.** A key that switches back to the last session.
- [ ] **Move tab.** Keys and a CLI command to reorder tabs.
  - Today: `tab.move` is in the protocol, with no key or `tab` subcommand.
- [ ] **Better capture.** `pane cat` options to join wrapped lines, trim trailing blank lines, and
  keep styles.
  - Rex: `rex capture --unwrap --trim --format=html|vt`
  - Today: `pane cat` has `--lines` and `--json`.

### Needs design

- [ ] **Port forwarding.** Open a remote dev server locally with one command.
  - Rex: `rex forward`
  - Direction: wrap `ssh -L` over the existing SSH connection setup, which fits ADR-003.
- [ ] **Move a pane to another tab** without stopping its program.
  - Rex: `rex move`
  - Today: `layout.swap` exists; a move needs a protocol addition.
- [ ] **User-defined actions.** Named lists of commands, bound to keys and listed in the palette.
  - Rex: Lua actions in `init.lua`
  - Direction: start with TOML, not a scripting runtime.
- [ ] **File copy.** Copy files to and from saved hosts. Low priority: plain `scp` already works.
  - Rex: `rex cp`
  - Direction: a thin `scp` wrapper that knows the names in `femux hosts`.

### Not planned

- **Built-in Tailscale and login server:** conflicts with REQ-PROTO-003 (no TCP listener) and ADR-003
  (OpenSSH only).
- **Native app:** a GUI client is a non-goal for 1.0 (§1.2).
- **Lua runtime:** the event stream and `--json` give most of the scripting value at a lower cost.
