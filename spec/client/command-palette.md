# Command palette

Fuzzy search over actions and subcommands.

- REQ-UI-043: Command palette (`prefix :`): fuzzy search over all bound actions and CLI subcommands.
  Note (0.8.3): no root key by default. `ctrl+p` was bound at the root until 0.8.1, but it is readline's and fish's history key and the usual fuzzy-finder key inside editors, which ADR-008 set out to avoid; `[keys.root] "ctrl+p" = "palette"` restores it.
  Note: actions are listed by name (`femux keys list`) with their description and key; choosing a CLI subcommand types `femux <subcommand> ` into the focused pane. Matching is subsequence-based.
  Note (0.11.4): the list scrolls with the selection, and while rows are hidden the title shows the position (`46/92`).
