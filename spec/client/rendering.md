# Rendering

Drawing, themes and image placement on the host terminal.

- REQ-UI-050: Output is diff-based; each frame is wrapped in synchronized output (mode 2026) when the host supports it.
  Note: support is probed at startup with `DECRQM 2026`, together with OSC 10/11/12, `DSR 996` (light/dark), the Kitty keyboard query and DA1.
  Note (0.12.0): the pane's terminal engine decides how many cells a character takes. termwiz and host terminals have other tables, and differ on emoji with a variation selector (`☁️`), joined emoji and characters newer Unicode versions made wide; until 0.11.4 one such character shifted the rest of its row, and what landed outside the cells the client knew of stayed on screen across tabs. The client now fits each cell to the engine's width (an emoji the pane keeps to one cell is drawn in its text form), blanks a disputed wide character's cells before writing it, and places the cursor again after it.
- REQ-UI-051: Theme from `[theme]` or, when `theme = "terminal"`, from OSC 10/11 queries at startup; light/dark follows mode 2031 when available.
  Note: `terminal` picks the built-in dark or light theme from the mode 2031 answer, else from the OSC 11 background's luminance. Other names come from the `theme` plugin (0.4.0): `dark`, `light`, `high-contrast`, or a path to a JSON file of `#rrggbb` colors over a `base`; unknown keys are errors. A theme the plugin cannot load falls back to `terminal` and says why in the status row. `femux reload` re-applies it.
  Note (0.6.1): mode 2031 reports the desktop's light/dark preference in some terminals (Ghostty), which can differ from the terminal's own colors, so the OSC 11 background's luminance decides and mode 2031 only applies when no background is reported. With a reported background, `terminal` colors the chrome from the terminal itself: text and accent-foreground are its foreground and background, bars and overlays its background tinted 5–8% toward the foreground, muted text halfway between, and accent, warn, ok and error its own palette's blue, yellow, green and red (ANSI 4, 3, 2, 1). Without one, the bundled dark or light theme applies.
  Note (0.11.3): on a terminal without truecolor each theme color is the nearest entry of the fixed part (16–255) of the 256-color palette.
- REQ-UI-052: Kitty graphics placements are re-emitted with pane offsets and clipped at pane bounds.
  Note: 0.2.0 implements the geometry and the `a=p` re-emission for `frame.images`; the daemon sends placements from 0.7.0 (GFX-*).
