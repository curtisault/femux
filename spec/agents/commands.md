# Agent commands

`femux agent`: list, wait, prompt, explain, resume.

`femux agent list`, `femux agent wait <pane> --until <state> [--timeout]`, `femux agent prompt <pane> "text" [--wait]`, `femux pane cat <pane> [--lines N]`, `femux agent explain <pane>` (prints the evidence behind the current state), `femux agent resume <pane>|--all` (REQ-AGT-006).

Note: `<pane>` defaults to `$FEMUX_PANE` for `wait` and `explain`. `list` shows panes with an `agent.state` (`--all`: every pane). `--until` takes a state or a comma-separated list (default `done,blocked,error`); `--timeout` is in seconds and exits 1 when it runs out. `prompt` sends the text as a paste followed by Enter; with `--wait` it first waits for the agent to start working when it was `done|blocked|error`, then for `done|blocked|error|exited`.
