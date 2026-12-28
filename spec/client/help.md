# Help

The scrolling key reference.

- REQ-UI-045: Help (`?`): a scrolling overlay over the panes listing every bound key of every table, grouped like the which-key panel, with what the prefix does; it takes most of the terminal's height, never all of it, and `q`, `esc` or `?` close it.
  Note (0.11.0): until 0.10.0 help was one flat list in a box the terminal's full height, cut off where it ran out of rows and closed by any key. The box is as wide as its longest row up to 80 columns and four fifths of the terminal's height (at least 8 rows), centered over the panes; the panel and the bar stay. The title row reads `help` and the prefix as typed (`prefix is ctrl+space`), the position (`12–38 of 94`) in the middle and the keys on the right (`j/k scroll · / filter · q close`); a `─` rule below it. The body, one column: a `how the prefix works` section of four rows (`prefix` then a key; `prefix prefix` sends the prefix; `prefix esc` cancels; `prefix space` keeps the table with no prefix until `esc`), then `prefix table` by group in which-key order (`panes`, `splits`, `tabs`, `session`, `ui`, plugin keys inside their group), then `copy mode`, then `root table` only when something is bound there. A row is the key in the key style padded to the widest key of its section, two spaces, the description; keys that differ only by direction or number fold into one row as `docs/prefixes.md` writes them (`h j k l  focus the pane in that direction`, `1-9  select that tab`). Section headers are bold with a blank row before them. `j`/`k`, `down`/`up` scroll a row, `ctrl+d`/`ctrl+u` half a box, `g`/`G` to either end, and the mouse wheel over the box scrolls; `/` filters rows by key, action name or description as the inbox does, `esc` clearing the filter before it closes. A click outside the box closes it. The same text generates `docs/prefixes.md`, so the two never drift.

  ```
  ╭─ help  prefix is ctrl+space              12–38 of 94      j/k scroll · / filter · q close ─╮
  │                                                                                           │
  │  prefix table                                                                             │
  │                                                                                           │
  │  panes                                                                                    │
  │  h j k l              focus the pane in that direction                                    │
  │  H J K L              grow the pane in that direction                                     │
  │  ctrl+h/j/k/l         put the next split on that side                                     │
  │  z                    zoom toggle                                                         │
  │  …                                                                                        │
  ╰───────────────────────────────────────────────────────────────────────────────────────────╯
  ```
