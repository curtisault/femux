# Message catalog

Requests, their answers and the input shapes.

| kind | dir | body (request) | response |
| --- | --- | --- | --- |
| `session.list` | c→d | – | `[{name, root, tabs, clients, created}]` |
| `session.create` | c→d | `{name, root?, file?}` | `{name}` |
| `session.attach` | c→d | `{name, tab?}` | `{view_id, snapshot}` |
| `session.detach` | c→d | `{view_id}` | – |
| `session.rename` | c→d | `{name, new}` | – |
| `session.kill` | c→d | `{name}` | – |
| `tab.create` | c→d | `{session, cwd?, cmd?, title?, index?}` | `{tab_id}` |
| `tab.select` | c→d | `{view_id, tab_id}` | – |
| `tab.close` | c→d | `{tab_id}` | – |
| `tab.move` | c→d | `{tab_id, index}` | – |
| `tab.rename` | c→d | `{tab_id, title}` | – |
| `layout.split` | c→d | `{pane_id, dir: "h"\|"v", ratio?, cwd?, cmd?, preselect?}` | `{pane_id}` |
| `layout.close` | c→d | `{pane_id}` | – |
| `layout.focus` | c→d | `{view_id, pane_id \| dir: "h"\|"j"\|"k"\|"l"}` | `{pane_id}` |
| `layout.resize` | c→d | `{pane_id, dir, delta_cells}` | – |
| `layout.swap` | c→d | `{a, b}` | – |
| `layout.equalize` | c→d | `{tab_id}` | – |
| `layout.rotate` | c→d | `{pane_id}` | – |
| `layout.zoom` | c→d | `{tab_id, on?: bool}` | `{zoomed}` |
| `layout.float` | c→d | `{pane_id, rect?}` | – |
| `layout.tile` | c→d | `{pane_id}` | – |
| `layout.set_scheme` | c→d | `{tab_id, scheme: "bsp"\|"master"\|"scroll"}` | – |
| `layout.get` | c→d | `{tab_id}` | `{tree}` |
| `layout.apply` | c→d | `{tab_id, tree}` | – |
| `pane.input` | c→d | `{pane_id, events: [KeyEvent\|MouseEvent\|Paste]}` | – |
| `pane.resize` | c→d | `{pane_id, cols, rows}` (views only) | – |
| `pane.signal` | c→d | `{pane_id, sig}` | – |
| `pane.info` | c→d | `{pane_id}` | `{id, tab, cwd, fg_pid, fg_cmd, title, exit?, meta}` |
| `pane.set_meta` | c→d | `{pane_id, set: {k: v}, unset: [k]}` | – |
| `pane.mark` | c→d | `{pane_id, mark: "a"-"z"}` | – |
| `pane.respawn` | c→d | `{pane_id, cmd?}` | – |
| `frame.subscribe` | c→d | `{view_id}` | – |
| `frame.ack` | c→d | `{view_id, frame_seq}` | – |
| `scrollback.read` | c→d | `{pane_id, from_line, count}` | `{lines: [[Cell]]}` |
| `scrollback.search` | c→d | `{pane_id, regex, from_line, dir, limit}` | `{matches: [{line, col, len}]}` |
| `scrollback.marks` | c→d | `{pane_id}` | `{prompts: [line]}` |
| `scrollback.clear` | c→d | `{pane_id}` | – |
| `clipboard.set` | c→d | `{text}` | – |
| `events.subscribe` | c→d | `{kinds?, session?, pane?, since?}` | – |
| `events.unsubscribe` | c→d | – | – |
| `store.snapshot` | c→d | – | `{ts}` |
| `server.info` | c→d | – | `{version, uptime, sessions, panes, clients}` |
| `server.stop` | c→d | `{kill_panes: bool}` | – |
| `server.debug` | c→d | `{level?: "warn"\|"debug"\|"trace"}` (0.11.1, ADR-024) | `{level, path, since}` |

Input event shapes:

```
KeyEvent   {t:"key", key: string, mods: ["ctrl","alt","shift","super"], text?: string, event: "press"|"repeat"|"release"}
MouseEvent {t:"mouse", x, y, button?, mods, event: "press"|"release"|"move"|"wheel_up"|"wheel_down"}
Paste      {t:"paste", text}
Cell       {ch: string, fg: Color, bg: Color, ul?: Color, attrs: u16, width: 1|2}
Color      "default" | u8 | [r,g,b]
```

- REQ-PROTO-030: Input is structured; the daemon encodes keys for each pane according to the modes the pane has requested (Kitty keyboard flags, bracketed paste, mouse modes).
