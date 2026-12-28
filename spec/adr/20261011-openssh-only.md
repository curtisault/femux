---
status: accepted
date: 2026-10-11
requirements: [PROTO-003, SEC-001]
superseded-by: null
cited-as: ADR-003
---

# Remote access goes through OpenSSH only

## Decision

OpenSSH only for remote.

## Why

No auth code to get wrong; users keep keys, MFA, agent forwarding.
