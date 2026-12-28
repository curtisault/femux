# Decisions

Architecture decision records, one per file, named `YYYYMMDD-<short-name>.md`: the date the decision was
recorded, then two to five words that say what it is about. `20261012-plugin-data-relay`, never
`protocol-schema-0.6`. The file's title states the decision in full.

Cite a record by its file name without `.md`. The first 24 had numbers, and code and specs still cite those, some
down to a row (`ADR-016 #5`): the last column and each file's `cited-as` resolve them. New records get no number.

A decision that replaces another sets the older one's `superseded-by`. Front matter also holds the status, the
date, the requirements it affects and, for protocol changes, the release.

| Record | Decision | Date | Cited as |
| --- | --- | --- | --- |
| [20261011-libghostty-vt-core](20261011-libghostty-vt-core.md) | The terminal core is libghostty-vt, in a Rust program | 2026-10-11 | ADR-001 |
| [20261011-frames-not-bytes](20261011-frames-not-bytes.md) | Clients get rendered frames, not bytes | 2026-10-11 | ADR-002 |
| [20261011-openssh-only](20261011-openssh-only.md) | Remote access goes through OpenSSH only | 2026-10-11 | ADR-003 |
| [20261011-sqlite-store](20261011-sqlite-store.md) | State is stored in SQLite | 2026-10-11 | ADR-004 |
| [20261011-compiled-in-plugins](20261011-compiled-in-plugins.md) | Plugins are compiled in and enabled in config | 2026-10-11 | ADR-005 |
| [20261011-agent-hooks-first](20261011-agent-hooks-first.md) | Agent state comes from hooks first, the screen last | 2026-10-11 | ADR-006 |
| [20261011-termwiz-client](20261011-termwiz-client.md) | The client draws with termwiz | 2026-10-11 | ADR-007 |
| [20261011-ctrl-space-prefix](20261011-ctrl-space-prefix.md) | The prefix is ctrl+space, and no root keys are bound | 2026-10-11 | ADR-008 |
| [20261011-restore-off-by-default](20261011-restore-off-by-default.md) | Restore is off until the user turns it on | 2026-10-11 | ADR-009 |
| [20261011-mit-license](20261011-mit-license.md) | The license is MIT | 2026-10-11 | ADR-010 |
| [20261011-linux-reference](20261011-linux-reference.md) | Linux is the reference, and macOS is supported | 2026-10-11 | ADR-011 |
| [20261011-json-grid-tests](20261011-json-grid-tests.md) | Tests assert on a JSON cell grid | 2026-10-11 | ADR-012 |
| [20261011-reload-on-request](20261011-reload-on-request.md) | Config changes apply on femux reload | 2026-10-11 | ADR-013 |
| [20261011-bare-viewer-first](20261011-bare-viewer-first.md) | The first release ships a bare viewer | 2026-10-11 | ADR-014 |
| [20261011-messages-and-feature-families](20261011-messages-and-feature-families.md) | Message bodies are maps, and features are message families | 2026-10-11 | ADR-015 |
| [20261011-tui-and-cli-read-protocol](20261011-tui-and-cli-read-protocol.md) | The TUI and CLI read everything from the protocol | 2026-10-11 | ADR-016 |
| [20261012-restored-panes-and-reload](20261012-restored-panes-and-reload.md) | Restored panes are marked, and reload is a request | 2026-10-12 | ADR-017 |
| [20261012-notify-relay-and-activity](20261012-notify-relay-and-activity.md) | The daemon relays notifications and records last activity | 2026-10-12 | ADR-018 |
| [20261012-agent-signals-to-plugins](20261012-agent-signals-to-plugins.md) | The daemon reports agent signals, and plugins interpret them | 2026-10-12 | ADR-019 |
| [20261012-plugin-data-relay](20261012-plugin-data-relay.md) | Plugins publish data the daemon only relays | 2026-10-12 | ADR-020 |
| [20261012-image-reads](20261012-image-reads.md) | Clients read each image once, in chunks or shared memory | 2026-10-12 | ADR-021 |
| [20261013-broadcast-and-hidden-floats](20261013-broadcast-and-hidden-floats.md) | Broadcast and hidden floats are tab state in the daemon | 2026-10-13 | ADR-022 |
| [20261014-cursor-mouse-and-dcs](20261014-cursor-mouse-and-dcs.md) | A pane's cursor, mouse mode and DCS output reach the client | 2026-10-14 | ADR-023 |
| [20261014-idle-agents-are-done](20261014-idle-agents-are-done.md) | An agent waiting in an event loop is judged by its screen | 2026-10-14 | – |
| [20261014-daemon-debug-level](20261014-daemon-debug-level.md) | The daemon sets the debug level, and clients follow | 2026-10-14 | ADR-024 |
