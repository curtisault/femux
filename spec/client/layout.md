# Layout

Schemes, floats, layout templates and pane headers.

- REQ-UI-010: Each tab arranges its tiled panes by one of three schemes, set with the palette actions `scheme bsp|master|scroll` (`layout.set_scheme`).

  | Scheme | Arrangement |
  | --- | --- |
  | `bsp` | the split tree as the user made it |
  | `master` | the first pane takes the left half, the others stack on the right at equal heights |
  | `scroll` | a strip of equally wide panes, two in view, that follows the focused pane |

  - **Preselection:** `prefix ctrl+h/j/k/l` (`preselect left|down|up|right`) chooses the side the next split goes to; the status line shows the choice.
  - **New tabs** start in `[layout] scheme`. `femux reload` applies a change to tabs created afterwards.
  - **Gaps:** `[layout] gaps = n` makes every separator `1 + 2n` cells wide with the border down the middle, or one cell where a split is too small for that. The outer edge gets no margin. `femux reload` applies it to open tabs.
- REQ-UI-011: Floating panes render above tiles; mouse drag moves and resizes them.
  Note: dragging a float's top border moves it, dragging its bottom-right corner resizes it; both send `layout.float` with the new rect (ADR-016 #5).
  Note (0.8.0): `prefix F` opens a scratch float (a new shell in the tab's directory, floated and focused) when the tab has none, and otherwise hides or shows the tab's floats (`tab.set floats_hidden`): hidden floats keep running, leave the screen and give up focus. `prefix o`/`O` focus the next/previous float, showing hidden ones (`g`/`G` until 0.8.1, when `o` was read as "other float" to match the `n`/`N` shape). A float's border carries its pane's title.
- REQ-UI-012: Layout templates can be saved and loaded by name (`femux layout save|load`); they serialize `layout.get` output plus cwd and cmd per pane.
  Note: one JSON file per name under `$XDG_STATE_HOME/femux/layouts/` (macOS: `~/Library/Application Support/femux/layouts/`); `load` opens a new tab and rebuilds the tree by splitting, re-running each pane's `cmd`; `list` names the files and `export` prints a template, or the current tab when no name is given.
- REQ-UI-013: Each tiled pane of a split tab has a header on the border row above it: the agent or program, its directory, and the agent's state, age and source. Borders take the color of what a pane's agent needs.
  Note (0.12.0): drawn in every 0.10.0 mock, but no requirement asked for it. `[layout] pane_headers` (default true) has the daemon keep a split tab's first row free, so there is a border row above the topmost panes too; the other headers use the separators already there. A lone or zoomed pane keeps the whole tab. What does not fit goes in this order: directory, source, age, state name. The header row belongs to the pane under it: accent with focus, else warning while its agent is `blocked`, error color after an error, else muted; other borders take the focused pane's color, then the most urgent neighbor's. While the panel has the keys, no pane shows focus or a cursor. A pane's marks (REQ-SESS-004) move into its header. `femux reload` applies the setting to open tabs.
