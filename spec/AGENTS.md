# Working in the spec

[SPEC.md](SPEC.md) maps every feature to its file; read the one you are working on and those it cites. How a
spec is written is in [HUMANS.md](HUMANS.md).

1. Work one branch at a time (`v0.1.0` first). Do not start `v0.N+1.0` until every requirement listed for `v0.N.0` has a passing test.
2. One commit series per requirement ID; commit messages start with the ID (`REQ-PTY-002: track foreground process group`).
3. Generate `femux-proto` from `spec/protocol/*.json`; if a message needs a field the schema lacks, change the schema first and record why in `spec/adr/`.
4. Never add a dependency on a terminal, UI or agent library inside `femux-daemon`.
5. When a requirement is ambiguous, choose the simplest reading, implement it, and add a one-line note under the requirement, in its spec file, prefixed `Note:`.
6. Update `spec/conformance.md` in the same commit as the test.
7. Keep `cargo clippy -D warnings` clean and `cargo test --workspace` green on every commit.
8. Review fixes go on the current patch branch (`v0.N.x`), never on the feature branch.
