# Session model

Sessions, tabs, the layout tree, marks and zoom.

- REQ-SESS-001: Hierarchy is server → sessions → tabs → layout tree → panes. A session has a name (unique per server), root dir, creation time.
- REQ-SESS-002: A tab's tiled panes form a binary tree whose nodes are `split{dir, ratio, children}` with exactly two children, and `pane{id}`. `ratio = {num, den}` is a rational in [0,1]: the first child's share of the space left after the separator. Floating panes are not in the tree; the tab lists them in `floats` as `{id, rect}`.
  - Panes never overlap. The separator is one cell wide, or wider with `[layout] gaps` (REQ-UI-010), and clients draw borders in it.
  - A pane closes when its process exits; an empty tab or session closes with it.
  - Decided in [20261011-messages-and-feature-families](../adr/20261011-messages-and-feature-families.md), rows 6 and 7.
- REQ-SESS-003: Every mutation MUST emit exactly one event (§4.6) after the mutation is applied.
  Note: a request that performs several mutations emits one event per mutation (e.g. `layout.split` emits `pane.spawned`, `layout.changed`, `layout.focused`).
- REQ-SESS-004: Marks: a pane may carry up to 26 single-letter marks per session (`a`–`z`), used by `jump_to_mark`.
  Note (0.8.0): `prefix M` opens the marks overlay: each mark of the session with its tab number and what its pane shows. A mark's letter or `enter` jumps there, `j`/`k` move, `x` deletes the selected mark (`pane.mark` with `clear`), `q` closes. A tiled pane shows its marks on the border above it (`'a 'b`).
- REQ-SESS-005: Zoom is a per-tab flag; a zoomed tab renders only its focused pane and the tab strip.
