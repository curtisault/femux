# Security

Who is trusted, and what a pane program may reach.

- REQ-SEC-001: No authentication code in femux. Local trust = same UID. Remote trust = OpenSSH.
- REQ-SEC-002: `clipboard.set` is allowed from any pane; clipboard read requests from panes are denied unless the fg command is in `[clipboard] read_allow`.
  Note (0.9.0): a read (OSC 52 `?`, OSC 5522) is decided when its bytes arrive, from the process in the pane's foreground at that moment, by command name (`read_allow = ["nvim"]`). An allowed read gets the newest clipboard text the daemon has seen (a `clipboard.set` or any pane's write; the daemon holds no clipboard of its own); a denied one gets an empty clipboard (EPERM for OSC 5522). `femux reload` applies the list.
- REQ-SEC-003: Metadata and titles are sanitized for control characters before rendering.
- REQ-SEC-004: DCS passthrough to the host terminal is off by default (`terminal.passthrough = false`).
  Note (0.9.0): off, DCS sequences a pane program emits are dropped inside the VT (sixel is decoded into an image regardless, REQ-GFX-002). On, the daemon forwards each one as `pane.passthrough` and a client showing the pane writes it to its host terminal verbatim, so programs can reach the outer terminal (`DCS tmux; … ST` style wrappers included). `femux reload` applies the setting. OSC 52 writes, Kitty graphics and synchronized output are not passthrough: they are handled by their own requirements.
- REQ-SEC-005: Environment persisted to the store is limited to `[env] allow` (default: `PATH HOME SHELL LANG LC_* TERM EDITOR`).
- REQ-SEC-006: (Deferred, 1.0) `femux update` verifies a signed checksum before replacing the binary and never restarts a running daemon.
- REQ-SEC-007: Over SSH, notifications are forwarded as events; sound files are never transferred, only names resolved on the client.
  Note (0.6.0): `notify.posted` carries the `[notify]` entry name (`event`), never an action; the client runs its own config's actions for it, so a remote's sound paths are never used.
