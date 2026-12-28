# Tabs

The tab strip, its markers and tab titles.

- REQ-UI-020: The tab strip shows index, title, a running indicator when the fg process is not the shell, an urgency marker on bell or agent state change in an unfocused tab, and a zoom marker.
  Note (0.10.0): the strip is the middle of the one bar (REQ-UI-030), not a row of its own: `1 shell  2 api ●●  3 docs ●  4 infra !  5 scratch`, the current tab in the accent style. When the row is short, titles truncate to fit before any tab is dropped, and tab numbers always show. The strip's legend (`● running · ! needs you · Z zoomed`) is gone; the help overlay explains the markers.
  Note: "not the shell" is `pane.info.fg_pid != pid` (ADR-016 #1); urgency (`!`) comes from `pane.bell` or a `pane.meta_changed` setting `agent.state` and clears when the tab is selected; zoom shows `Z`.
  Note (0.12.0): a tab with a blocked agent carries `■`, one with a failed agent `✗`, until that is no longer so; `!` cleared on a visit although the agent still waited. The panel's tab rows do the same.
- REQ-UI-021: Title precedence: user rename > OSC 2 > fg command > cwd basename.
  Note (0.6.1): while the shell itself is in the foreground (the pane runs no other program), the title is `<shell> <dir>` (`~` for home, else the last path component) instead of the shell's OSC 2 title, which is usually that same information spelled `~ - fish`. A program's OSC 2 title still beats its command name. The session navigator and window navigator show the same titles as the tab strip.
