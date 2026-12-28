# Writing specs

One feature per file, in the directory of the part of femux it belongs to. Add new files to the map in
[SPEC.md](SPEC.md).

## Requirements

- Each requirement has a permanent ID, `REQ-<AREA>-NNN`. Never renumber or reuse one: tests, commits and
  [conformance.md](conformance.md) cite them.
- **MUST** = required; **MUST NOT** = forbidden; **SHOULD** = recommended; **MAY** = optional.
- State one checkable rule, with its condition and result.
- An indented `Note:` under a requirement records a reading or a later change, with the version that made it.
- Do not copy what the code or a schema already defines. The message, event and command tables are generated: run
  the command in their `BEGIN generated` line. Config keys are listed only in
  [config.example.toml](config.example.toml).

## Shape of a new spec

Existing files keep the text they had in the single-file spec. A new or rewritten one uses these headings, and
leaves out any that would be empty:

| Heading | Holds |
| --- | --- |
| Goals | Who needs this and why; what is in and out of scope |
| Concepts | Terms, defined once, in the spec that introduces them |
| Behavior | Requirements a person can see: normal flow, limits, errors |
| Acceptance criteria | Setup → action → expected result, for the requirements above; no new rules |
| Technical | Requirements on how it is built: protocol, data, processes, constraints |

A feature not built yet opens with "Proposal, not a description of shipped behavior."

## Decisions

A choice with a real alternative is a decision record in [adr/](adr/README.md), named
`YYYYMMDD-<short-name>.md`.
