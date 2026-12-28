# Schema and handshake

Where message types come from, and how client and daemon agree on features.

## Schema

- REQ-PROTO-010: Message schemas live in `spec/protocol/*.json` (JSON Schema draft 2020-12). Rust types in `femux-proto` are generated from them at build time; hand-edited types are a build failure.
  Note: types are generated into `OUT_DIR` by `crates/femux-proto/build.rs`, so there is no checked-in type to hand-edit; the supported JSON Schema subset is documented there and anything outside it fails the build.
- REQ-PROTO-011: Every message is `{id: u64, kind: string, body: map}`. Requests get a response with the same `id`; events have `id = 0`.
  Note: a response's kind is its request's kind (`hello` → `hello_ok`); failures use kind `error`. See ADR-015 for the other catalog refinements.
- REQ-PROTO-012: Unknown fields MUST be ignored; unknown `kind` MUST return `error{code: "unknown_kind"}`.

## Handshake

```
client → hello {proto: 1, client: "femux-tui/0.2.0", features: [...], term: {cols, rows, colors: "truecolor", kitty_graphics: bool, kitty_keyboard: bool, sixel: bool, sync_output: bool}}
daemon → hello_ok {proto: 1, server: "name", version: "0.2.0", features: [...], seq: <current>}
```

- REQ-PROTO-020: A client missing a feature loses that action; the connection is kept.
  Note: features are message families (kind prefixes); a request outside the intersection of client and daemon features gets `feature_missing` (ADR-015 #10).
- REQ-PROTO-021: Protocol major version mismatch returns `error{code: "proto_version"}` and closes.
