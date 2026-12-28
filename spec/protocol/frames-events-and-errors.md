# Frames, events and errors

What the daemon sends without being asked, and its error codes.

## Frames (d→c)

```
frame {view_id, frame_seq, full: bool, panes: [{pane_id, rect, cells: [ {x,y,run:[Cell]} ], cursor: {x,y,shape,visible,blink}, mouse, scroll_offset}], tab: {id, title, index, count}, images: [{id, pane_id, placement}]}
```

- REQ-PROTO-040: A client acks frames with `frame.ack`; the daemon keeps at most one unacked frame per view and coalesces newer state into it.
- REQ-PROTO-041: After `session.attach` and after any `events_lost`, the next frame MUST be `full: true`.

## Events (d→c, `id = 0`)

`session.created|renamed|closed`, `tab.created|selected|closed|moved|renamed`, `layout.changed{tab_id, tree}`, `pane.spawned|exited{code}|fg_changed{pid, cmd}|cwd_changed|title_changed|meta_changed{set,unset}|bell`, `view.attached|detached|resized`, `store.snapshot`, `events_lost{from,to}`.
  Note (0.9.0): `pane.passthrough{pane_id, data}` carries one DCS sequence a pane program emitted, base64, only while `[terminal] passthrough = true` (REQ-SEC-004); like `pane.output` it is never retained for `since`.
  Note (0.11.1): `server.debug_changed{level}` follows every `server.debug` that changes the level, so attached clients log at the daemon's level (REQ-LOG-003).

## Errors

`error {id, code, message, data?}`. Codes: `unknown_kind`, `proto_version`, `not_found`, `conflict`, `invalid`, `denied`, `feature_missing`, `internal`.
