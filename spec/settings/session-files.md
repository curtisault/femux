# Session files

Launchable workspaces and `femux launch`.

Session files: `~/.config/femux/sessions/<name>.toml`.

```toml
name = "writing"
root = "~/writing"
tabs = 4

[[tab]]
title = "editor"
command = "nvim"
restore = true

[[tab]]
command = "git status"
cwd = "~/writing/notes"
```

- REQ-CFG-001: Tabs beyond the listed `[[tab]]` entries open as plain shells in `root`.
  Note: `tabs` counts every tab; with fewer `[[tab]]` entries the rest are shells in `root`, and with none at all the session still opens one. Paths in `root` and `cwd` may start with `~`.
- REQ-CFG-002: `femux launch writing` creates the session from its file; `femux launch writing --tabs 4 --dir ~/writing -- nvim 'git status'` is equivalent and MAY write the file with `--save`.
  Note: `launch` is the `launcher` plugin's subcommand. `<arg>` is a path when it contains `/`, ends in `.toml` or names a file, else `sessions/<arg>.toml`; the session is named by the file's `name`, else its stem. The flag form applies when `--tabs`, `--dir` or `-- commands` is given; each command after `--` is one tab. A session that already exists is attached to, not recreated. `launch` starts the daemon if needed and attaches afterwards when run from a terminal outside femux; `--detach` and `--json` do not attach.
