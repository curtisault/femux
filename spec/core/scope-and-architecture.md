# Scope and architecture

What femux is for, what it leaves out, its layers and its crates.

## Goals

- Processes survive client exit and SSH drops; optionally survive daemon restart and reboot.
- tmux-level reliability and scriptability with modern defaults: vim modal navigation, BSP tiling, tabs, info bar, Kitty graphics.
- Agent state from authoritative signals first, inference last.
- SSH-first remote work that reuses OpenSSH; femux never authenticates anyone itself.
- Built-in plugins enabled in config; no runtime plugin manager.
- A protocol stable enough for third-party clients by 1.0.

## Non-goals for 1.0

- GUI or native-rendering client.
- Third-party plugin runtime.
- Native Windows (WSL is supported as Linux).
- tmux configuration compatibility.

## Platforms

Linux (reference) and macOS. Both are checked before a merge (REQ-BUILD-003). Where behavior differs, Linux is normative and macOS is best-effort; the difference MUST be documented at the requirement.

## Architecture

```
┌──────────────┐  ┌──────────────┐  ┌──────────────────┐
│ TUI client   │  │ CLI/scripts  │  │ third-party      │
└──────┬───────┘  └──────┬───────┘  └────────┬─────────┘
       └─────────────────┼───────────────────┘
                 protocol (msgpack over unix socket, SSH-tunneled)
                         │
┌────────────────────────┴────────────────────────────┐
│ daemon: PTY manager · terminal state (libghostty-vt) │
│         query proxy · session model · client views   │
│         store (SQLite) · event bus · graphics        │
└──────┬──────────────────────────────┬───────────────┘
       │ spawn/read/write/signal      │ events out, metadata in
┌──────┴──────────┐          ┌────────┴──────────────────┐
│ shell/agent     │          │ built-in plugins          │
│ processes       │          │ agents · infobar · notify │
└─────────────────┘          │ git · clipboard · …       │
                             └───────────────────────────┘
```

Layer rules:

- REQ-ARCH-001: The daemon MUST NOT contain rendering, keybinding, theme or agent-detection code.
- REQ-ARCH-002: Every client, the CLI and every plugin MUST communicate with the daemon only through the protocol in §4.
- REQ-ARCH-003: The client MUST be restartable and upgradable while panes keep running.
- REQ-ARCH-004: A single `femux` binary ships; `femux daemon` runs the server, plain `femux` attaches and starts a daemon if none is running.
  Note (0.11.4): when the daemon it starts exits instead, the command fails within about half a second with the last problem that daemon logged and the path of the log.

## Crate layout

```
femux/
  Cargo.toml                workspace
  spec/                     SPEC.md (index), one file per feature, protocol/*.json, config.example.toml, adr/, conformance.md
  crates/
    femux-proto/            generated types, framing, handshake
    femux-vt/               libghostty-vt binding (build.rs invokes zig), cell diff
    femux-daemon/           pty, vt, query proxy, session model, views, store, bus, graphics, socket
    femux-client/           modes, layout engine, tab strip, infobar host, navigators, renderer (termwiz)
    femux-cli/              the `femux` binary; embeds client and daemon
    femux-plugin/           plugin traits and the daemon-plugin runner (REQ-PLUG-002)
    femux-config/           config.toml and session-file parsing (SPEC §10)
    femux-log/              the JSON Lines log, levels, rotation and metrics (§3.9, 0.11.1)
    femux-test/             headless harness
    plugins/
      agents/ infobar/ notify/ git/ clipboard/ graphics/ shell-integration/ broadcast/ which-key/ recorder/ hosts/ theme/ launcher/
```
