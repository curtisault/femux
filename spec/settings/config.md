# Configuration

`config.toml`: every section, validation and reload.

`~/.config/femux/config.toml`, validated on load with line-numbered errors. Reload with `femux reload`.

Note: `femux reload` validates the file, then the daemon applies `keep_alive`, `[terminal] scrollback_lines` (for new panes), `[restore]`, `[env] allow` and `[notify]` (both sides of the notify plugin re-read it), and attached clients re-read their keys, prefix, mouse, borders, tab strip, info bar, which-key delay and theme, resizing their view when the tab strip or bar moving changes the pane area. `[daemon] name` and `[plugins] enabled` take effect on the next start. An invalid file changes nothing (ADR-017 #3).

[config.example.toml](../config.example.toml) lists every key with its default. A test loads it and compares it with
the built-in defaults. `$FEMUX_CONFIG` names another file to read instead of `~/.config/femux/config.toml`.

- REQ-CFG-003: Unknown keys are errors, not warnings.
  Note: every table of `config.toml` and of session files rejects unknown keys and names the line; enum-like values (`scheme`, `borders`, positions, `mode_keys`) reject unknown values the same way. A bad config stops every command. `femux config check` validates the config and every session file; `femux config edit` seeds a missing config with the defaults from `spec/config.example.toml`.
