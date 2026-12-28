# CLI

Subcommands, pane addresses and scripting.

`femux` (attach or start), `femux daemon [--foreground]`, `femux attach [session] [--host h] [--stdio]`, `femux ls`, `femux new <name>`, `femux kill <name>`, `femux launch <name|file>`, `femux tab new|close|rename|select`, `femux pane split|close|focus|resize|info|set|cat|send|wait|signal|respawn`, `femux layout save|load|list|export`, `femux agent …`, `femux integration install|uninstall`, `femux keys list|explain`, `femux config check|edit`, `femux reload`, `femux reload`, `femux update [--check]`, `femux hosts add|list|rm`, `femux notify test`, `femux graphics list [pane]`, `femux git tab|tabs|rm`, `femux broadcast on|off`, `femux record`, `femux debug on|off|status|path|snapshot|tail` (0.11.1).

- REQ-CLI-001: Every subcommand has `--json` output.
- REQ-CLI-002: Inside a pane, commands default to that pane (`$FEMUX_PANE`).
  Note: the pane's tab and session default the same way (`pane.info`); outside femux, `tab new` needs `--session` unless exactly one session exists. `tab select` switches every attached client of the session (ADR-016 #8); tab indexes are resolved with the read-only `session.tabs` (ADR-016 #11).
  Note (0.11.4): `femux keys list` and `keys explain` include the keys enabled plugins bind, and `explain` takes a key as the list shows it, with its table (`prefix z`).
- REQ-CLI-003: Shell completions for bash, zsh, fish are generated from the CLI definition.
  Note: `femux completions <shell>`, including the subcommands plugins add.
- REQ-CLI-004: Commands that take a pane accept its address, `session:tab.pane`, as well as its id.
  Note (0.12.0): `api:2.1` is the first pane of session `api`'s second tab. The tab is its number from 1 or its title; without `.pane` it is the tab's focused pane, and without a session (`:2.1`) the current pane's. Panes count from 1 as the splits nest, left to right and top to bottom, then the floats. `femux agent list` prints addresses; its JSON has both. An address names a place, so it can mean another pane after one closes: a long script keeps the id from `pane info`.
- REQ-CLI-005: `femux pane send` types into a pane and `femux pane wait` blocks until something happens in it, so scripts need no sleeps.
  Note (0.12.0): `send` pastes its text and presses Enter (`--no-enter`: not), `--key` presses keys as the config writes them. `wait` takes one of `--for <regex>` (a line on the screen now, or any line printed since, even if it has scrolled away), `--quiet <seconds>` and `--exit` (prints the code); `--timeout` ends it with exit status 1. A regex also matches the command line that was typed. Once the history is full, a line that scrolls away between two looks can be missed. Both use existing requests; the protocol is unchanged.

Note (0.6.0): `hosts` is enabled by default. `femux daemon --ensure` starts a daemon only if none runs and prints its socket (what `--forward` hosts ask the remote for).

Note (0.11.1): `--debug[=trace]` is a global flag accepted before any subcommand (REQ-LOG-003); `femux debug` is core, not a plugin, so it works with every plugin disabled.

Note (§11): `launch`, `config check|edit` and `reload` arrive in 0.3.0; `agent`, `update`, `hosts` and `notify` with their milestones (0.5.0, 1.0, 0.6.0, 0.5.0). `integration install` ships early (0.2.0) because its hook target, `femux pane set`, exists.
