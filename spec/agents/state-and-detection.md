# Agent state and detection

The states an agent can be in, and the tiers of evidence for them.

## Goals

A person running several agents sees which one needs them without looking at each pane. A wrong `blocked` is
costly: it raises a notification, and answering it types into the agent's prompt. femux therefore trusts what an
agent reports about itself first, then its process, then its screen
([20261011-agent-hooks-first](../adr/20261011-agent-hooks-first.md)).

## Concepts

- **State:** one of `idle`, `working`, `blocked` (waits for an answer), `done` (finished its turn), `error`, `exited`.
- **Agent metadata:** the pane metadata that holds the result.

  | Key | Holds |
  | --- | --- |
  | `agent.state` | the state |
  | `agent.source` | what it rests on: `hook`, `osc`, `process` or `heuristic` |
  | `agent.since` | when the state began, ms since epoch |
  | `agent.name` | the agent |
  | `agent.evidence` | the reason in one line, which `femux agent explain` prints |

- **Tier:** how far a source is trusted.

  | Tier | Sources | Evidence | Runs on |
  | --- | --- | --- | --- |
  | 1 | `hook`, `osc` | the agent's own report | every platform |
  | 2 | `process` | an agent starting or quitting | every platform |
  | 2 | `process` | what its process waits for | Linux |
  | 3 | `heuristic` | output, silence and the screen | where tier 2 cannot read the process |

- **Known agent:** `claude`, `codex`, `opencode`, `cursor-agent`, `aider`, `gemini`, `goose`, `amp`, `crush`, `qwen`,
  `omp`, `pi`, and any command in `[agents] commands`.
- **Silence:** no output for `agents.blocked_after_ms` (default 1500).
- **Open question:** what tiers 2 and 3 look for in the last eight non-blank rows of the screen. Either a selected
  choice (`❯ 1. Yes`, `› 2. No`, `> 1. Allow`), or a yes/no prompt (`(y/n)`, `[y/N]`, `(yes/no)`, `press enter`). Above
  the last row, a yes/no prompt counts only while nothing follows it. A lone `>` or `❯`, a closing `?` or `:`, and an
  unselected list are not open questions.

## Behavior

- REQ-AGT-001 (tier 1): An agent's own report sets its state: `agent.state` set by a hook or `femux pane set`, OSC `9;4` progress (0 → `idle`, 1–3 → `working`), or the private `OSC 7777;state=<s>`.
  - A bare `agent.state` counts as `source=hook`; femux adds `agent.source` and `agent.since`. A value that is not a state is ignored.
  - A report can arrive before femux notices the agent's process. One up to 2 s old then stands, instead of the `working` that a new agent starts with.
- REQ-AGT-002 (tier 2): femux recognises a known agent in a pane and follows its process from start to exit.
  - **Recognition:** by its foreground command, under the name it was started with (`claude` links to a file named after its version); behind `node`, `bun`, `deno` or `python`, by the script's name; or by the command the pane was started with (`femux tab new -- claude`). A pane that carries `agent.name` is followed too.
  - **Start and exit:** an agent that starts is `working`. When the shell is back in the foreground it is `exited`, 1 s later `idle`, and `agent.name` is dropped, so the next command is not taken for the agent.
  - **While it runs (Linux only):** from `/proc/<pid>/stat` and `wchan`:

    | Process | State |
    | --- | --- |
    | Running, or output within the silence limit | `working` |
    | Silent, asleep in a terminal read (`tty_read`, `wait_woken`) | `blocked` |
    | Silent, asleep in an event loop (`poll`, `select`, `epoll`, `pipe_read`), open question on screen | `blocked` |
    | Silent, asleep in an event loop, no open question | `done` |
    | Silent, asleep in anything else | `working` |

    The screen is read once per silence. While the state holds, `agent.evidence` is refreshed at most every 5 s. Why the screen decides: [20261014-idle-agents-are-done](../adr/20261014-idle-agents-are-done.md).
  - **After a daemon restart:** agent metadata from before it is removed, except `agent.session` (REQ-AGT-006).
- REQ-AGT-003 (tier 3): Where tier 2 cannot read the agent's process (macOS, or a shell that stays in the foreground while it runs the agent), and no report has come from the agent, output means `working`. A silence after output means `blocked` with an open question on screen, else `done`.
  - Once an agent has reported, tier 3 stays quiet, with one exception: when output arrives `agents.hold_ms` or more after a reported `blocked`, it reads the screen, and the state is `working` if the question is gone.
- REQ-AGT-004: A higher tier always overrides a lower one. A lower tier overrides a higher one only when that state is at least `agents.hold_ms` old (default 5000) and the pane has changed since: new output, or a new foreground process.
  - Reading the same quiet process again is not a change, so a reported `done` stands until the agent does something.
  - An agent starting or quitting ends the protection at once.
  - omp also reports when a question is answered, and animates its screen while it waits. Its reported `blocked` stands until it reports again or its process ends.

## Acceptance criteria

- Claude Code sits at its prompt on Linux without hooks → after 1.5 s of silence it is `done`, not `blocked`.
- The same pane shows a menu with `❯ 1. Yes` and a footer below it → `blocked`, and the evidence quotes the menu line.
- An agent's last line is "Want me to open a PR?" → `done`.
- A hook reports `done`, and nothing happens for a minute → still `done`, with `source=hook`.
- An agent quits → `exited`, then `idle` 1 s later; a `vim` started in that pane has no agent state of its own.
