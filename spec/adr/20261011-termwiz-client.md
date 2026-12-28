---
status: accepted
date: 2026-10-11
requirements: [UI-050, UI-052]
superseded-by: null
cited-as: ADR-007
---

# The client draws with termwiz

## Decision

`termwiz` for the client.

## Why

Kitty keyboard and graphics support; drives multiplexing in WezTerm.

## Note

termwiz has no Kitty graphics output. `Change::Image` emits only iTerm2 images and panics on cropped or raw RGBA images; `escape::apc::KittyImage` omits the `ESC \` terminator and does not chunk payloads. The client writes Kitty APCs itself (termwiz encodes the keys; the client appends ST and chunks at 4096 bytes). Spike §16-2 confirmed clipping on resize this way.
