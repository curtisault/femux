# PTY manager

Processes: spawning, signals, the foreground program and the environment.

- REQ-PTY-001: One PTY per pane, created with `openpty`; the child is placed in its own session and process group.
- REQ-PTY-002: The daemon MUST track the foreground process group (`tcgetpgrp`) of each pane and expose fg pid, command name and cwd via `pane.info`.
- REQ-PTY-003: Pane output MUST be read on a dedicated task and fed to that pane's VT without blocking other panes.
- REQ-PTY-004: Signals (`SIGINT`, `SIGTERM`, `SIGKILL`, `SIGHUP`, `SIGWINCH`) MUST be deliverable via `pane.signal`.
  Note: signals go to the pane's foreground process group, as if typed at the terminal.
  Note (0.11.3): a pane whose process has not started yet (a staggered re-run, REQ-STORE-005) has no process group, so `pane.signal` answers an error.
- REQ-PTY-005: Pane IDs are ULIDs and MUST be stable across daemon restarts when restore is enabled.
  Note: ids are ULIDs from 0.1.0; with restore enabled, sessions, tabs and panes come back with their saved ids (0.3.0).
- REQ-PTY-006: Environment passed to a pane MUST be filtered by `[env] allow` before persistence; the live environment is unfiltered.
  Note (0.11.3): a variable whose name or value is not UTF-8 reaches the pane but is not persisted. A request whose handler panics answers `internal` and the daemon keeps serving; the panic is in the log.
- REQ-PTY-007: New panes MUST set `TERM=xterm-256color` (overridable), `TERM_PROGRAM=femux`, `TERM_PROGRAM_VERSION`, `FEMUX_PANE=<ulid>`, `FEMUX_SOCKET=<path>`.
