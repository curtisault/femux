---
status: accepted
date: 2026-10-14
release: 0.11.0
requirements: [AGT-002, AGT-003, AGT-004]
superseded-by: null
---

# An agent waiting in an event loop is judged by its screen

## Decision

Only a sleep in a terminal read means `blocked` by itself. When a silent agent sleeps in an event loop, femux reads
the screen: an open question is `blocked`, anything else `done`. A lower tier replaces an older higher-tier state only
after new output or a new foreground process.

## Why

A Node agent such as Claude Code parks its main thread in `do_epoll_wait` whether it waits for the next prompt, for a
permission answer or for the network. Until 0.10.0 tier 2 read any such sleep as `blocked`, so every idle agent was.
On 2026-10-14 the inbox listed two idle Claude Code panes as `blocked`, a desktop notification was raised, and `y` or
`n` would have been typed into their prompts as a new message.

Hooks only hid this. Tier 2 reads the process on every tick while a hook speaks only on events, so once the hold ran
out, a reported `done` turned back into `blocked`. A change in the process's own wait does not count as new either:
an idle event loop wakes on its timers.

## Alternatives

- **Read more shapes as questions.** A lone `>` or `❯` is the agent's own input prompt, a closing `?` or `:` is often the
  end of its answer, and an unselected list is often part of it. 0.12.0 dropped these from tier 3 as well, which had
  missed menus with a footer and taken "Want me to open a PR?" for a question.
- **Read the process on macOS.** Never tried: the planned experiment could not be run. macOS has hooks, starts and
  exits, and tier 3.
