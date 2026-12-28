# Tests

The harness and what each kind of test must cover.

- REQ-TEST-001: `femux-test` starts a daemon on a temp socket, connects as a client, and exposes `screen(pane) -> Grid` (JSON cell grid) plus `screen_text(pane) -> String` for debugging.
- REQ-TEST-002: Every REQ ID in a milestone appears in `spec/conformance.md` with at least one test name; CI fails on an unmapped requirement.
  Note: the check covers every requirement in the spec but those marked `(Deferred`, and fails on a listed test that does not exist.
- REQ-TEST-003: Protocol tests validate every message against its JSON Schema in both directions.
- REQ-TEST-004: Golden tests for the VT use recorded byte streams and expected grids; the same fixtures run against libghostty-vt in CI.
  Note: the byte streams and grids are written in the femux-vt tests; there are no recorded fixture files.
- REQ-TEST-005: Client rendering tests run against a virtual terminal (vt100 crate) and compare rendered output.
  Note: not the vt100 crate. The client's tests render into a termwiz `Surface`, and femux-cli's `paint` test runs the client in a pane of another femux, whose terminal engine holds what a host would show.
- REQ-TEST-006: Agent detection tests feed scripted process states and output into the daemon and assert on `agent.state` and `agent.source`.
- REQ-TEST-007: The spec's structure is tested: its links resolve, SPEC.md maps every feature file, each requirement ID is defined once, decision records are named and listed as `spec/adr/README.md` says, the crate table in ARCHITECTURE.md matches the manifests, and the message, event and command tables match the schemas and the CLI.
