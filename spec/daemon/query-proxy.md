# Query proxy

How the daemon answers terminal queries from pane programs.

- REQ-QRY-001: Terminal queries from pane programs (DA1, DA2, XTVERSION, OSC 10/11/12 color queries, Kitty keyboard query, DECRQM for 2026/2031/2004/1006) MUST be answered by the daemon.
- REQ-QRY-002: Answers derive from the capabilities reported by the attached client at `hello`; with no client attached, conservative defaults apply.
  Note: the session's panes answer with the capabilities of the most recently attached client; when its last view detaches they fall back to the defaults.
- REQ-QRY-003: A pane program MUST never receive bytes from the host terminal directly.
