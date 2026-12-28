# Tests

The harness and what each kind of test must cover.

- REQ-TEST-001: `femux-test` starts a daemon on a temp socket, connects as a client, and exposes `screen(pane) -> Grid` (JSON cell grid) plus `screen_text(pane) -> String` for debugging.
- REQ-TEST-002: Every REQ ID in a milestone appears in `spec/conformance.md` with at least one test name; CI fails on an unmapped requirement.
- REQ-TEST-003: Protocol tests validate every message against its JSON Schema in both directions.
- REQ-TEST-004: Golden tests for the VT use recorded byte streams and expected grids; the same fixtures run against libghostty-vt in CI.
- REQ-TEST-005: Client rendering tests run against a virtual terminal (vt100 crate) and compare rendered output.
- REQ-TEST-006: Agent detection tests feed scripted process states and output into the daemon and assert on `agent.state` and `agent.source`.
