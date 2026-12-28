# Modes and keys

The three modes, the prefix, the default bindings and copy mode.

- REQ-UI-001: Three modes: `terminal` (default; keys go to the focused pane), `normal` (vim motions act on layout), `copy` (scrollback).
- REQ-UI-002: Prefix (default `ctrl+space`, list allowed) enters a one-shot `prefix` table; `prefix prefix` sends the prefix to the pane; `prefix space` enters sticky `normal`; `prefix esc` cancels.
  Note: sticky `normal` uses the prefix table directly; `esc`, `space` or the prefix key returns to `terminal`. An unbound key after the prefix is swallowed and named in the status line; `esc` is swallowed silently.
  Note (0.8.3): `prefix esc` used to enter sticky `normal`. It now cancels, since `esc` is the reflex after an accidental prefix, and `space` is the easy key to reach after `ctrl+space`.
- REQ-UI-003: A which-key overlay lists available chords after `ui.which_key_delay_ms` (default 400).
  Note: the panel is the `which-key` plugin's; with the plugin disabled the delay passes silently and the table still works.
  Note: the panel splits the pane area's width into up to four even columns (at least 30 cells each). Groups stay whole and in order, cut so the tallest column is shortest; text is clipped to its column with `…`, and descriptions drop parenthetical asides (help keeps them).
- REQ-UI-004: Prefix-less bindings (`alt+h/j/k/l`) exist but are off by default.

Default bindings (prefix table unless noted):

| key | action |
| --- | --- |
| `h j k l` | focus left/down/up/right |
| `H J K L` | resize in direction |
| `-` / `\|` (also `\`) | split below / right |
| `x` | close pane (confirm if fg process ≠ shell) |
| `z` | zoom toggle |
| `f` | float/tile toggle |
| `=` | equalize |
| `r` | rotate split |
| `e` | swap (exchange) with next |
| `t` / `T` | new tab / rename tab |
| `n` / `p` (also `N`) / `1-9` | next / previous / nth tab |
| `m<a-z>` / `'<a-z>` | set / jump to mark |
| `o` / `O` | next / previous float |
| `[` | copy mode |
| `]` | paste |
| `s` | session navigator |
| `S` | new session (asks for a name) |
| `w` | pane navigator |
| `:` | command palette |
| `b` / `ctrl+b` | toggle the panel / focus it (0.10.0) |
| `d` | detach |
| `?` | help (scrolls; `q` closes, 0.11.0) |
| `space` | sticky normal mode |

Copy mode: `hjkl`, `w b e`, `0 $`, `gg G`, `ctrl+u/d`, `/ ? n N` (regex), `v V ctrl+v` select, `y` yank (OSC 52 + clipboard.set), `[ ]` previous/next prompt mark, `q` exit.

Note (0.8.3): the table was re-keyed so that one rule covers it: a lowercase letter acts or opens the list it names (`s` sessions, `w` panes, `b` panel, `i` inbox), and shift on a letter means the same object the other way, its overview or a new one (`n`/`N` tabs, `o`/`O` floats, `m`/`M` marks, `t`/`T` tabs, `f`/`F` floats, `s`/`S` sessions, `h`/`H` focus and resize). `p` stays previous tab beside `N`, and `]` stays paste beside `[` copy mode, as in tmux. Splits moved to `-` and `|` (with `\` for those who would rather not hold shift), swap to `e` for exchange, and float cycling to `o`/`O`; `W`, `v`, `g` and `G` are unbound. Until 0.8.1 the table had `s`/`v` splits, `w` swap, `g`/`G` floats and `S`/`W` navigators.
Note (0.8.3): `S` opens a `new session` prompt holding the focused pane's directory name (empty in the home directory). `enter` creates the session rooted in that directory and switches to it; `esc` cancels; a name already taken is refused and named in the status line.
Note (0.8.3): `docs/prefixes.md` is the user-facing key reference. Its tables are generated from the default bindings and every built-in plugin's keys; femux-cli `plugins::tests::prefixes_doc_matches_the_default_bindings` fails when they drift, and `UPDATE_DOCS=1` rewrites them.
Note: `]` pastes the newest server clipboard text the client has seen (its own yank or any `clipboard.changed`). `s`, `w` and `b` open the navigators and the panel (the side nav until 0.10.0) from 0.4.0 (they were inert in 0.2.0). `x` confirms when the pane's foreground process is not its shell (`pane.info.pid`). Action names for `[keys.*]` are listed by `femux keys list`.
