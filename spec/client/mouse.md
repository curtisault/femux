# Mouse

Clicks, wheel and drag selection.

- REQ-UI-053: Mouse support is on by default and fully disableable.
  Note: `[input] mouse = false` disables reporting entirely. A click focuses the pane under it and is forwarded; wheel events are forwarded to the pane (in copy mode they scroll the view); clicking the tab strip selects a tab.
  Note (0.9.0): dragging with the left button selects text in the pane under it and releasing copies the selection the way `y` does in copy mode (OSC 52 on the host plus `clipboard.set`). The selection is linear from the press to the release in reading order, trailing blanks trimmed per line, lines joined with newlines, and stays highlighted until the next key or click. A pane whose program tracks the mouse (frame `mouse`, ADR-023) gets the drag instead, unless `shift` is held, which always selects. With `mouse = false` nothing is selected.
  Note (0.12.0): when a drag copies text, a slanted band of light crosses the selection once, left to right in 450 ms, to say so; `[ui] copy_animation = false` turns it off. A selection of blanks copies nothing and shows none. The next key or click ends it with the selection, and nothing is redrawn once it is over. Copy mode closes on `y`, so it shows none.
