# Lifecycle

How the daemon stops, and what survives it.

- REQ-LIFE-001: `SIGTERM` to the daemon MUST snapshot state, then exit without killing panes if restore is enabled, or kill panes with `SIGHUP` if not.
  Note: the snapshot is taken first, before anything else can change. With restore enabled femux sends no SIGHUP, but the kernel still hangs up each PTY when the daemon exits, so processes survive only as restored panes; keeping them alive needs the live handoff of REQ-LIFE-003. `server.stop` SIGHUPs when `kill_panes` is true or restore is off.
  Note (0.11.4): a panic anywhere in the daemon does not end it: its locks are not poisoned, a request that panics answers `internal`, the resize and snapshot tasks start again a second later, and the exit still cleans up the panes and the socket when its snapshot fails.
- REQ-LIFE-002: The daemon MUST exit when the last session is closed unless `daemon.keep_alive = true`.
  Note: when a request closes the last session (or is `server.stop`), its reply is written before the daemon begins to exit.
- REQ-LIFE-003: (Deferred, post-1.0) Live handoff of PTY fds to a new daemon via `SCM_RIGHTS`. Fd ownership MUST remain in the PTY manager so this stays possible.
