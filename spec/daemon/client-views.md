# Client views

Several clients on one session, and whose size wins.

- REQ-VIEW-001: Multiple clients MAY attach to one session; each has its own current tab, size and mode.
- REQ-VIEW-002: A tab's size is the minimum width and height across clients currently viewing it.
- REQ-VIEW-003: Clients on different tabs MUST NOT constrain each other.
- REQ-VIEW-004: Pane resize from a view change MUST be debounced (default 50 ms) to avoid resize storms.
