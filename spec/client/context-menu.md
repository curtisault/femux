# Context menu

The right-click menu on panes and tabs.

- REQ-UI-046: Context menu: a right click on a pane opens a small menu of actions for that pane at the pointer; on a tab in the bar, for that tab. `enter` or a click runs the highlighted item, `esc` or a click elsewhere closes it.
  Note (0.11.0): the menu is a box in the overlay background with a one-line border in the accent color, its top-left corner at the pointer, moved only as far as keeping it whole inside the terminal needs; the first item starts highlighted in the selection color, `j`/`k` and the arrows move, the mouse hovering over a row highlights it. A pane's items are `split right`, `split below`, `zoom` (`unzoom` while zoomed), `float` (`tile` while floating), `rename tab`, `mark pane` (asks for the letter), `send right-clicks to this pane` (`open the menu on right-click` while sending), `close pane` (confirming as `x` does); each runs the same action as its key, so the menu is the §5.1 table a mouse user can see. A tab's items are `new tab`, `rename tab`, `close tab` (confirming when a pane of it runs a program). A pane whose program tracks the mouse (frame `mouse`, ADR-023) gets the right click instead of a menu, as does a pane told to with `send right-clicks`; `shift` with the right click opens the menu in either case, the way `shift` forces a drag to select (REQ-UI-053). `send right-clicks` is this client's and lasts until it is turned off or the pane closes. `[input] mouse = false` disables the menu with the rest.

  ```
  ┌──────────────────────────────────┐
  │ split right                      │   ← highlighted
  │ split below                      │
  │ zoom                             │
  │ float                            │
  │ rename tab                       │
  │ mark pane                        │
  │ send right-clicks to this pane   │
  │ close pane                       │
  └──────────────────────────────────┘
  ```
