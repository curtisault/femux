---
status: accepted
date: 2026-10-11
requirements: [VT-001, BUILD-001]
superseded-by: null
cited-as: ADR-001
---

# The terminal core is libghostty-vt, in a Rust program

## Decision

Rust; libghostty-vt via Zig at build time.

## Why

Ghostty-identical emulation; strong binding ecosystem; pure-Rust VT as later fallback.
