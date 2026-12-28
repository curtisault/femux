# femux — Specification

Version 0.4 (draft) · 2026-10-12 · License: MIT

femux is a terminal multiplexer written in Rust. A session daemon owns processes, a versioned protocol carries state, and clients render. Agent tracking and every other feature are plugins over that core. This directory is the single source of truth for an implementing agent. Requirement IDs (`REQ-*`) are stable; tests, commits and PRs reference them.

Conventions: MUST / SHOULD / MAY as in RFC 2119. "Daemon" is `femux daemon`; "client" is the TUI unless stated; "pane" is one PTY plus its terminal state.

There is one file per feature, grouped by the part of femux it belongs to. The § numbers are those of the
former single-file spec. Code comments and other files cite them, so they keep their meaning here.

## Core

| Spec | Covers | § |
| --- | --- | --- |
| [Scope and architecture](core/scope-and-architecture.md) | What femux is for, what it leaves out, its layers and its crates. | 1, 2, 12 |
| [Security](core/security.md) | Who is trusted, and what a pane program may reach. | 7 |

## Daemon

| Spec | Covers | § |
| --- | --- | --- |
| [PTY manager](daemon/pty.md) | Processes: spawning, signals, the foreground program and the environment. | 3.1 |
| [Terminal state](daemon/terminal-state.md) | Each pane's screen and scrollback, and the frames made from them. | 3.2 |
| [Query proxy](daemon/query-proxy.md) | How the daemon answers terminal queries from pane programs. | 3.3 |
| [Session model](daemon/session-model.md) | Sessions, tabs, the layout tree, marks and zoom. | 3.4 |
| [Client views](daemon/client-views.md) | Several clients on one session, and whose size wins. | 3.5 |
| [Event bus](daemon/event-bus.md) | Event ordering, filters, replay and pane metadata. | 3.6 |
| [Graphics](daemon/graphics.md) | Kitty images and sixel: storage, placement and limits. | 3.7 |
| [Lifecycle](daemon/lifecycle.md) | How the daemon stops, and what survives it. | 3.8 |
| [Logging, telemetry and debug mode](daemon/logging.md) | The log every femux process writes, debug mode and `femux debug`. | 3.9 |
| [Persistence](daemon/persistence.md) | The SQLite store, snapshots and restore. | 6 |

## Protocol

| Spec | Covers | § |
| --- | --- | --- |
| [Transport](protocol/transport.md) | The socket, SSH attach and framing. | 4.1 |
| [Schema and handshake](protocol/schema-and-handshake.md) | Where message types come from, and how client and daemon agree on features. | 4.2, 4.3 |
| [Message catalog](protocol/messages.md) | Requests, their answers and the input shapes. | 4.4 |
| [Frames, events and errors](protocol/frames-events-and-errors.md) | What the daemon sends without being asked, and its error codes. | 4.5, 4.6, 4.7 |

## Client (TUI)

| Spec | Covers | § |
| --- | --- | --- |
| [Modes and keys](client/modes-and-keys.md) | The three modes, the prefix, the default bindings and copy mode. | 5.1 |
| [Layout](client/layout.md) | Schemes, floats, layout templates and pane headers. | 5.2 |
| [Tabs](client/tabs.md) | The tab strip, its markers and tab titles. | 5.3 |
| [Info bar](client/info-bar.md) | The one bar and its modules. | 5.4 |
| [Navigators](client/navigators.md) | The session navigator and the pane navigator. | 5.5 |
| [Panel](client/panel.md) | The collapsible left column and its sections. | 5.5 |
| [Command palette](client/command-palette.md) | Fuzzy search over actions and subcommands. | 5.5 |
| [Inbox](client/inbox.md) | Agents that need attention, and answering them in place. | 5.5 |
| [Help](client/help.md) | The scrolling key reference. | 5.5 |
| [Context menu](client/context-menu.md) | The right-click menu on panes and tabs. | 5.5 |
| [Rendering](client/rendering.md) | Drawing, themes and image placement on the host terminal. | 5.6 |
| [Mouse](client/mouse.md) | Clicks, wheel and drag selection. | 5.6 |

## Plugins

| Spec | Covers | § |
| --- | --- | --- |
| [Plugins](plugins/plugin-model.md) | Plugin traits, activation and the built-in list. | 8 |

## Agents

| Spec | Covers | § |
| --- | --- | --- |
| [Agent state and detection](agents/state-and-detection.md) | The states an agent can be in, and the tiers of evidence for them. | 9.1, 9.2 |
| [Agent hooks and resume](agents/hooks-and-resume.md) | Installing agent hooks, and continuing a conversation after a restart. | 9.2 |
| [Agent commands](agents/commands.md) | `femux agent`: list, wait, prompt, explain, resume. | 9.3 |
| [Notifications](agents/notifications.md) | The `[notify]` table and what each action does. | 9.4 |

## Settings and CLI

| Spec | Covers | § |
| --- | --- | --- |
| [Configuration](settings/config.md) | `config.toml`: every section, validation and reload. | 10 |
| [Session files](settings/session-files.md) | Launchable workspaces and `femux launch`. | 10 |
| [CLI](settings/cli.md) | Subcommands, pane addresses and scripting. | 11 |

## Project

| Spec | Covers | § |
| --- | --- | --- |
| [Build](project/build.md) | The pinned toolchain and what CI runs. | 12 |
| [Milestones and branches](project/milestones.md) | What each version holds, and when it is done. | 13 |
| [Tests](project/tests.md) | The harness and what each kind of test must cover. | 14 |
| [Risks and spikes](project/risks.md) | The risks named for 0.1.0 and how each was to be settled. | 16 |

## Everything else

| Path | What | § |
| --- | --- | --- |
| [HUMANS.md](HUMANS.md) | How to write a spec, a requirement and a decision record | |
| [AGENTS.md](AGENTS.md) | Instructions for the implementing agent | 17 |
| [adr/](adr/README.md) | Decision records: why things are the way they are | 15 |
| [protocol/*.json](protocol/) | JSON Schemas the protocol types are generated from | 4 |
| [config.example.toml](config.example.toml) | Every config key with its default | 10 |
| [conformance.md](conformance.md) | Each requirement and the tests that cover it | |
| [design/](design/README.md) | Mocks of the TUI | |
| [ARCHITECTURE.md](ARCHITECTURE.md) | How the parts fit together, and why | |
