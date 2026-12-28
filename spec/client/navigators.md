# Navigators

The session navigator and the pane navigator.

- REQ-UI-040: Session navigator (`s`; `S` starts a new one): full-screen list of sessions with tab counts, agent summary, last activity; `enter` attaches, `x` kills, `r` renames, `/` filters.
  Note: each session row shows its root, agent summary and tab count (`attached` for this client's own); `tab` expands a session to its tabs; created, last activity (ADR-018 #1), tab, pane and client counts sit under the preview. `n` creates a session; `x` asks first, and killing the attached session first moves this client to another one. `enter` attaches by detaching this client's view and attaching to the chosen session.
  Note (0.8.1): the list shows sessions only until `tab` expands one; every row names its kind (`session api`, `tab 1 fish ~`), the session row's right side reads `5 tabs · attached`, and the footer counts tabs, panes and clients. A session's tabs never appear as sessions.
  Note (0.11.3): a name the daemon refuses (already taken, empty) shows its reason in the bar row, for new and renamed sessions and tabs; the session chip changes only once the daemon has renamed the session.
  Note (0.11.4): the navigators open with the attached session (`s`) or the focused pane (`w`) selected, not the first row.
- REQ-UI-041: Window navigator (`w`): tree of sessions → tabs → panes with a live preview of the selected pane.
  Note (0.8.1): named the pane navigator (`PANES` on the bar, action `panes`): femux has no window object, a tab owns its layout of panes, and the tree's leaves are panes. Pane rows are titled like the tab strip (`● fish ~`, or the program and its directory).
  Note: the preview reads the selected pane's screen with `scrollback.read` every 500 ms; `enter` goes to the pane, attaching to its session when it is another one.
