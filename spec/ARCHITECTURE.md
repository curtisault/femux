# femux architecture

How the parts fit together, and why. The rules themselves are in the feature specs ([SPEC.md](SPEC.md)), and each
larger choice has a [decision record](adr/README.md). Where this page and a spec disagree, the spec is right.

First written Oct 10, 2026 · @Curtis Ault

## Overview

femux is three layers: a daemon that owns processes, a protocol, and clients that render. Everything else, agent
tracking included, is a plugin over that core. Goals, non-goals and the diagram are in
[Scope and architecture](core/scope-and-architecture.md).

The split gives three things:

- Panes keep running when a client quits, crashes, is upgraded or loses its SSH link.
- The daemon stays small, because it knows nothing about keys, themes or agents.
- Every feature can be scripted, because the CLI, the client and the plugins use the same requests.

**From a keystroke to the screen**

1. The client reads a key, and either acts on it or sends it as `pane.input`.
2. The daemon encodes it the way that pane's program asked for and writes it to the PTY.
3. The program's output is read by the pane's own task and fed to its terminal (libghostty-vt).
4. For each view, the daemon sends a frame with the cells that changed since the last one.
5. The client draws the cells, adds its own chrome, and writes the difference to the host terminal.

## The daemon

The daemon is the one process that must not fail, so it does the least: run PTYs, keep terminal state, hold the
sessions, save them, and answer requests. A panic in a request or a background task is contained and logged
(REQ-LIFE-001).

| Part | Job | Spec |
| --- | --- | --- |
| PTY manager | Starts processes, delivers signals, tracks the foreground program | [PTY](daemon/pty.md) |
| Terminal state | One libghostty-vt terminal per pane: screen, scrollback, modes | [Terminal state](daemon/terminal-state.md) |
| Query proxy | Answers programs that ask the terminal about itself | [Query proxy](daemon/query-proxy.md) |
| Session model | Sessions, tabs, the layout tree, floats, marks, zoom | [Session model](daemon/session-model.md) |
| Views | Each client's current tab and size | [Client views](daemon/client-views.md) |
| Images | Holds Kitty images and decoded sixels, so a reattach shows them | [Graphics](daemon/graphics.md) |
| Event bus | Tells subscribers about every change, in order | [Event bus](daemon/event-bus.md) |
| Store | Saves it all to SQLite | [Persistence](daemon/persistence.md) |

**Concurrency.** The daemon runs on tokio. The session model sits behind one lock and each pane's terminal behind its
own, so a pane printing fast does not hold up the others. Each pane has a task that reads output, one that writes input,
and one that polls the foreground program every 250 ms. The lock order is always session model, bus, terminal.

**Slow clients.** At most one frame per view is unacknowledged. Changes made meanwhile are merged into the next frame,
so a slow SSH link gets the newest screen instead of a backlog, and never slows another client. A subscriber that falls
too far behind on events is told which ones it lost.

**Restarting the daemon.** The kernel hangs up every PTY when the daemon exits, so processes do not survive it. With
restore on, sessions come back with shells in the right directories, and only panes marked `restore = true` run their
command again. All PTY file descriptors are kept in one place so that a live handoff stays possible (REQ-LIFE-003).

## The protocol

One protocol serves the client, the CLI, plugins and third parties: length-prefixed MessagePack over a Unix socket.

- **The schema comes first.** The Rust types are generated from [`protocol/*.json`](protocol/) at build time, and tests
  check every message against it both ways.
- **Features, not versions, decide what works.** The handshake exchanges a feature list. A client that lacks a feature
  loses that action, not the connection ([Schema and handshake](protocol/schema-and-handshake.md)).
- **Frames, not bytes.** Clients get cells and never parse a pane's escape sequences
  ([20261011-frames-not-bytes](adr/20261011-frames-not-bytes.md)). The one exception is DCS passthrough, off by default (REQ-SEC-004).
- **Structured input.** Clients send keys, mouse events and pastes, not bytes, because only the daemon knows which modes
  a pane asked for.
- **History stays in the daemon.** Search, prompt marks and scrollback are requests, so copy mode never copies a whole
  history over the link.

**Remote.** `femux attach --host` runs the user's own `ssh` and speaks the protocol over it, on stdin and stdout or through
a forwarded socket. There is no TCP listener and no login code ([Transport](protocol/transport.md)).

## The client

The TUI client turns keys into requests and frames into a screen. It holds only what can be rebuilt by attaching
again.

- **Modes and actions.** Keys, the palette, the context menu and the mouse all lead to one set of actions
  ([Modes and keys](client/modes-and-keys.md)). Help and [docs/prefixes.md](../docs/prefixes.md) are generated from it.
- **Layout is shared.** The daemon computes where panes go, since every client of a tab sees the same one. The client only
  chooses where its bar and [panel](client/panel.md) go, and tells the daemon what space is left.
- **Drawing.** Everything goes into a termwiz surface, and only the differences reach the host terminal
  ([Rendering](client/rendering.md)).

## Plugins

Plugins are crates compiled into the binary and enabled in config
([20261011-compiled-in-plugins](adr/20261011-compiled-in-plugins.md)). There is no runtime loader: a new one arrives as a
pull request. The list is in [Plugins](plugins/plugin-model.md).

| Surface | Runs in | Can |
| --- | --- | --- |
| Daemon | the daemon's process | Subscribe to events, send requests, set pane metadata |
| Client | the client | Add bar modules, actions, key bindings, overlays, themes |
| CLI | the `femux` command | Add subcommands |

A daemon plugin connects to the socket like any client, even though it shares the process. That keeps agent logic out
of the daemon, and lets a plugin move to a process of its own without changes.

## Agent state

Agent state is ranked by how far its source can be trusted: the agent's own hooks, then its process, then its screen.
Each state carries its source, so the UI can show how sure it is. Reading screens is the last resort because every
agent's screen is different and changes between releases.

State is pane metadata, and changes are events. The bar, the inbox, notifications and `femux agent wait` all read the
same thing ([Agent state and detection](agents/state-and-detection.md)).

## Trust

femux trusts processes of the same user, and OpenSSH for everything remote ([Security](core/security.md)). What follows
from that:

- A pane program can upset its own pane, but the daemon's parser stands between it and the host terminal.
- Any local process can set a title or metadata, so clients treat them as untrusted text.
- Restore can run commands again. It is therefore off by default and also needs a flag per tab.
- Only allowed environment variables are saved, so tokens stay out of the store.

## Problems that shaped it

Gaps found while reviewing the first design, and what each one led to.

| Problem | Answer |
| --- | --- |
| With frames instead of bytes, copy mode could not reach history | `scrollback.*` requests, answered by the daemon |
| Programs ask the terminal for colors and features, and nothing answered | The query proxy, using what the attached client's terminal reports |
| Keys forwarded as the host encodes them break per-pane modes | Structured input, encoded by the daemon |
| Several clients of different sizes on one session | Views: the smallest client on a tab sets its size, and other tabs are unaffected |
| A stalled SSH link piled up stale frames | One unacknowledged frame per view |
| Process states come from Linux's `/proc` | macOS relies on hooks and the screen; Linux is the reference |

## Crates

One crate per boundary, so the protocol and the daemon can be tested without a terminal.

| Crate | Holds | Uses |
| --- | --- | --- |
| `femux-proto` | Types generated from the schemas, framing, handshake | – |
| `femux-vt` | Safe binding to libghostty-vt, which Zig builds; cell changes, input encoding, images | – |
| `femux-config` | `config.toml` and session files | – |
| `femux-log` | The log, its levels and metrics | `femux-config` |
| `femux-plugin` | Plugin traits, and the loop that runs a daemon plugin | `femux-log`, `femux-proto` |
| `femux-daemon` | The daemon | `femux-config`, `femux-log`, `femux-proto`, `femux-vt` |
| `femux-client` | The TUI client | `femux-log`, `femux-plugin`, `femux-proto` |
| `femux-cli` | The `femux` binary: subcommands, with the client, daemon and plugins inside | `femux-client`, `femux-config`, `femux-daemon`, `femux-log`, `femux-plugin`, `femux-proto` |
| `femux-test` | Headless harness: starts a daemon, drives it, checks its screen | `femux-daemon`, `femux-plugin`, `femux-proto` |
| `plugins/*` | One crate per built-in plugin, each behind a Cargo feature | `femux-config`, `femux-plugin`, `femux-proto` |

Neither the client nor a plugin may use `femux-daemon` or `femux-vt`, and the daemon may not use a UI library. Tests
check both.

## Left open

Possible because of how the layers are cut, and not built:

- A tmux control-mode adapter that translates to this protocol.
- A pure-Rust terminal core in place of libghostty-vt, which would remove the need for Zig.
- Keeping processes alive across a daemon upgrade, by handing over the PTY file descriptors.
- Clients other than the TUI: native terminals, editors, mobile.

## The name

femux is Fe, iron, plus mux.
