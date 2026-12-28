# Milestones and branches

What each version holds, and when it is done.

Each minor version is one feature set and one GitButler branch named `v0.N.0`. Patch branches `v0.N.1`, `v0.N.2`, … stack on it and hold only review fixes and hotfixes. A branch is done when every requirement it lists has a passing test in `spec/conformance.md`.

An accepted stack merges to `main` in order and is tagged. A fix that a later version needs in an earlier one goes on the earlier version's patch branch.

Note (0.11.1): 0.11.1 is a feature patch at the user's request, as 0.8.1–0.8.3 were: it stacks on `v0.11.0` and adds the debug tooling needed to diagnose 0.11.0's agent-state fixes in daily use.

| Version | Requirements | Acceptance |
| --- | --- | --- |
| 0.1.0 | ARCH-*, PTY-*, VT-001–005, QRY-*, SESS-*, VIEW-*, EVT-*, LIFE-001–002, PROTO-*, BUILD-*, plus a bare viewer client (attach to one session, show one pane, type into it, `prefix d` to detach) | Harness can create a session, split, run `ls`, assert on the cell grid, detach and reattach with identical screen |
| 0.2.0 | UI-001–012, UI-020–021, UI-043, UI-050–053, CLI-*, plugins `clipboard`, `shell-integration`, `which-key` | Daily-driver for local use; all default bindings work; copy mode search passes tests |
| 0.3.0 | STORE-*, CFG-*, plugin `launcher` | Kill daemon, restart, layout returns; `femux launch` from file and flags |
| 0.4.0 | UI-030–033, UI-040–042, plugins `infobar`, `theme` | Bar on all four sides with every built-in module; navigators and side nav |
| 0.5.0 | AGT-*, NOTIFY-*, UI-044, plugins `agents`, `notify` | Claude Code hook reports states; chime plays on done; `femux agent wait` returns |
| 0.6.0 | SEC-007, plugin `hosts`, `attach --stdio`, socket forwarding | Attach over SSH; detach survives link drop; remote notifications play locally |
| 0.7.0 | GFX-*, plugin `graphics` | `kitten icat` and `mpv --vo=kitty` work inside a pane; images survive reattach |
| 0.8.0 | SESS-004 marks UI, float UI, plugins `git`, `broadcast`, `recorder` | Worktree tabs, broadcast typing, asciinema recording |
| 0.9.0 | SEC-002 (`read_allow`), SEC-004 (`passthrough`), UI-053 drag selection, VT-002 cursor shapes (ADR-023) | A pane in `read_allow` reads the clipboard back and one outside it gets nothing; `passthrough = true` lets a DCS reach the host; drag-and-release copies text; neovim's insert cursor is a bar |
| 0.10.0 | UI-020, UI-030–033 one bar; UI-042 panel with `workspace` and `agents`; `[bar]` and `[panel]` config | One row carries session, mode, tabs and modules at top or bottom and degrades right side first; `prefix b` opens a left panel whose sections collapse, `ctrl+b` focuses it, its width follows config or a drag; mocks in `spec/design/` |
| 0.11.0 | UI-045 help overlay, UI-046 context menu; AGT-002/004 idle agents are `done`, not `blocked`; UI-044 row text | `?` opens a grouped, scrolling, filterable help at four fifths of the height, closed by `q`, every default binding in it and `docs/prefixes.md` generated from the same text; a right click on a pane or a tab opens a menu whose items run the §5.1 actions; an idle Claude Code pane reads `done` in the inbox and the bar, `blocked` only with a question on screen and a hook's `done` stays put; an inbox row shows the agent's last real line, not its footer |
| 0.11.1 | LOG-001–008 logging, telemetry and debug mode (ADR-024 `server.debug`); `[debug]` config | `femux --debug` attaches with the daemon, client and CLI all writing one `<state dir>/logs/<server>.jsonl`; `femux debug on` switches a running server and the bar says `DEBUG`; a forced panic in daemon or client leaves a `proc.panic` record and a restored terminal; an agent state change shows as `agent.propose` and `agent.state` with its evidence; `metrics` arrive every 10 s; `femux debug tail --follow --level warn --json` streams problems as they happen; no record holds typed text, pane output or clipboard contents |
| 0.11.3 | Fixes from the 0.11.2 review: PLUG-004 (`git`), PTY-004, PTY-006, STORE-004, UI-040, UI-044, UI-051 | `femux git rm` never deletes a nested worktree; a non-UTF-8 environment or a panicking request leaves the daemon serving; `n` in the inbox never confirms a menu; a refused rename keeps the client on its session; the themes are readable in 256 colors |
| 0.11.4 | Smaller fixes from the same review: LIFE-001, LOG-001, LOG-007, ARCH-004, CLI-001, UI-040, UI-041, UI-043 | A panic in a background task leaves the daemon serving; a snapshot of 45 panes is complete; a daemon that cannot start says why at once; `keys explain i` knows the inbox; the navigators open where you are; the palette scrolls |
| 0.12.0 | AGT-002, AGT-005 and AGT-006 (detection on every platform, current hooks, resume), UI-013, UI-020, UI-032 and UI-044 (pane headers, state colors, questions, other sessions), CLI-004 and CLI-005 (addresses, `pane send`, `pane wait`), PLUG-004 (`git tab` starts a command) | A Claude Code pane without hooks is recognised on macOS; each pane of a split says what runs in it and what it needs; a script drives a pane as `api:2.1` without sleeps; one command starts an agent on its own branch; `femux agent resume --all` continues what a restart cut off |
| 1.0.0 | Scoped in a release spec (`spec/RELEASE.md`), written when a release is ready; the protocol is not frozen before then | Set by the release spec |
