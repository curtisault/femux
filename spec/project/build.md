# Build

The pinned toolchain and what CI runs.

- REQ-BUILD-001: `cargo build --release` on Linux and macOS with a pinned Zig (`rust-toolchain.toml` + `zig-version`) produces one binary.
- REQ-BUILD-002: MSRV is the current stable at the time of 0.1.0 and is pinned.
- REQ-BUILD-003: CI runs `cargo clippy -D warnings`, `cargo test --workspace`, and the conformance suite on Linux; the same task passes on macOS before a merge.
  Note (0.12.0): until 0.11.4 CI ran macOS on every push too. GitHub often has no macOS runner free and then fails the job without starting it, so a red check said nothing about the code. `mise run ci` on a Mac is the macOS check; the `ci` workflow started by hand runs it on GitHub.
