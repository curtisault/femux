# Configuration

`config.toml`: every section, validation and reload.

`~/.config/femux/config.toml`, validated on load with line-numbered errors. Reload with `femux reload`.

Note: `femux reload` validates the file, then the daemon applies `keep_alive`, `[terminal] scrollback_lines` (for new panes), `[restore]`, `[env] allow` and `[notify]` (both sides of the notify plugin re-read it), and attached clients re-read their keys, prefix, mouse, borders, tab strip, info bar, which-key delay and theme, resizing their view when the tab strip or bar moving changes the pane area. `[daemon] name` and `[plugins] enabled` take effect on the next start. An invalid file changes nothing (ADR-017 #3).

```toml
[daemon]
name = "default"
keep_alive = false

[input]
prefix = ["ctrl+space"]
mode_keys = "vi"
prefixless_nav = false        # alt+h/j/k/l

[layout]
scheme = "bsp"                # bsp | master | scroll
gaps = 0
pane_headers = true           # name and agent state on the border above each pane of a split tab
borders = "single"            # single | heavy | double | spaces

[bar]
position = "bottom"           # top | bottom
modules = ["agents", "git", "cpu", "mem", "net", "clock"]
interval_ms = 1000
running_indicator = "●"

[panel]
open = false
width = 28
sections = ["workspace", "agents"]

[terminal]
scrollback_lines = 10000
kitty_graphics = true
sixel = true
passthrough = false

[restore]
enabled = false
scrollback = false
scrollback_lines = 2000
stagger_ms = 100

[env]
allow = ["PATH", "HOME", "SHELL", "LANG", "LC_*", "TERM", "EDITOR"]

[clipboard]
read_allow = []

[theme]
name = "terminal"             # terminal | <bundled name> | path to json

[agents]
enabled = true
blocked_after_ms = 1500
hold_ms = 5000
commands = []                 # more commands to treat as agents, such as a wrapper script

[notify]
agent_done = { sound = "bell", desktop = true, only_when_hidden = true }

[debug]                       # 0.11.1, REQ-LOG-*
level = "warn"                # warn | debug | trace: what a daemon starts at
max_mb = 64                   # rotate the log past this size
metrics_interval_ms = 10000   # debug mode only

[plugins]
enabled = ["agents", "infobar", "notify", "clipboard", "shell-integration", "which-key", "launcher"]

[keys.prefix]
"s" = "split down"
"v" = "split right"
# any action name from `femux keys list`
```

- REQ-CFG-003: Unknown keys are errors, not warnings.
  Note: every table of `config.toml` and of session files rejects unknown keys and names the line; enum-like values (`scheme`, `borders`, positions, `mode_keys`) reject unknown values the same way. A bad config stops every command. `femux config check` validates the config and every session file; `femux config edit` seeds a missing config with the defaults from `spec/config.example.toml`.
