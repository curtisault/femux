---
status: accepted
date: 2026-10-11
requirements: [VT-002]
superseded-by: null
cited-as: ADR-002
---

# Clients get rendered frames, not bytes

## Decision

Frames over bytes.

## Why

Removes double emulation; enables non-terminal clients; scrollback served by daemon.
