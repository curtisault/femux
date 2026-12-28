//! Requests about panes and their frames.

use super::*;

impl Daemon {
    /// `pane.resize`.
    pub(super) fn pane_resize(self: &Arc<Self>, st: &mut State, r: m::PaneResize) -> R<Response> {
        let tab_id = st.pane(&r.pane_id)?.tab.clone();
        let tab = st.tabs.get_mut(&tab_id).unwrap();
        let Some((_, rect)) = tab.floats.iter_mut().find(|(p, _)| *p == r.pane_id) else {
            return Err(invalid(
                "only floating panes are resized directly; tiled panes follow the layout",
            ));
        };
        rect.w = r.cols.max(1);
        rect.h = r.rows.max(1);
        self.layout_changed(st, &tab_id);
        Ok(Response::PaneResize(m::Empty {}))
    }

    /// `pane.signal`.
    pub(super) fn pane_signal(self: &Arc<Self>, st: &mut State, r: m::PaneSignal) -> R<Response> {
        let pane = st.pane(&r.pane_id)?;
        let sig = match r.sig {
            m::Signal::Sigint => Signal::SIGINT,
            m::Signal::Sigterm => Signal::SIGTERM,
            m::Signal::Sigkill => Signal::SIGKILL,
            m::Signal::Sighup => Signal::SIGHUP,
            m::Signal::Sigwinch => Signal::SIGWINCH,
        };
        // Signals go to the foreground process group, like a key typed at the terminal.
        let group = pty::foreground(pane.master.as_ref()).unwrap_or(pane.pid);
        pty::signal_group(group, sig).map_err(|e| (m::ErrorCode::Internal, e.to_string()))?;
        Ok(Response::PaneSignal(m::Empty {}))
    }

    /// `pane.set_meta`.
    pub(super) fn pane_set_meta(
        self: &Arc<Self>,
        st: &mut State,
        r: m::PaneSetMeta,
    ) -> R<Response> {
        let scope = st.pane_scope(&r.pane_id);
        let pane = st
            .panes
            .get_mut(&r.pane_id)
            .ok_or_else(|| not_found("pane"))?;
        let set = r.set.unwrap_or_default();
        let unset = r.unset.unwrap_or_default();
        for k in &unset {
            pane.meta.remove(k);
        }
        pane.meta.extend(set.clone());
        self.emit(
            m::PaneMetaChanged {
                pane_id: r.pane_id,
                set,
                unset,
                ..Default::default()
            },
            scope,
        );
        Ok(Response::PaneSetMeta(m::Empty {}))
    }

    /// `pane.mark`.
    pub(super) fn pane_mark(self: &Arc<Self>, st: &mut State, r: m::PaneMark) -> R<Response> {
        let mark = r
            .mark
            .chars()
            .next()
            .filter(|c| c.is_ascii_lowercase() && r.mark.len() == 1)
            .ok_or_else(|| invalid("mark must be a-z"))?;
        let session = st
            .session_of_pane(&r.pane_id)
            .ok_or_else(|| not_found("pane"))?;
        let marks = &mut st.sessions.get_mut(&session).unwrap().marks;
        let clear = r.clear == Some(true);
        if clear {
            // Only this pane's mark goes (ADR-022).
            if marks.get(&mark) != Some(&r.pane_id) {
                return Err(not_found("mark on this pane"));
            }
            marks.remove(&mark);
        } else {
            marks.insert(mark, r.pane_id.clone());
        }
        let scope = st.pane_scope(&r.pane_id);
        self.emit(
            m::PaneMarked {
                pane_id: r.pane_id,
                mark: r.mark,
                cleared: clear.then_some(true),
                ..Default::default()
            },
            scope,
        );
        Ok(Response::PaneMark(m::Empty {}))
    }

    /// `pane.respawn`.
    pub(super) fn pane_respawn(self: &Arc<Self>, st: &mut State, r: m::PaneRespawn) -> R<Response> {
        let pane = st
            .panes
            .get_mut(&r.pane_id)
            .ok_or_else(|| not_found("pane"))?;
        Self::kill_pane(pane);
        if r.cmd.is_some() {
            pane.cmd = r.cmd;
        }
        pane.restored = false;
        let tab_id = pane.tab.clone();
        self.start_process(st, &r.pane_id)?;
        self.emit(
            m::PaneSpawned {
                pane_id: r.pane_id.clone(),
                tab_id,
                ..Default::default()
            },
            st.pane_scope(&r.pane_id),
        );
        Ok(Response::PaneRespawn(m::Empty {}))
    }

    /// `frame.subscribe`.
    pub(super) fn frame_subscribe(
        self: &Arc<Self>,
        st: &mut State,
        conn: &ConnCtx,
        r: m::FrameSubscribe,
    ) -> R<Response> {
        let v = st.view_mut(&r.view_id)?;
        if v.conn != conn.id {
            return Err((
                m::ErrorCode::Denied,
                "view belongs to another connection".into(),
            ));
        }
        v.frames.subscribed = true;
        v.frames.need_full = true;
        v.frames.unacked = None;
        v.frames.wake.notify_one();
        Ok(Response::FrameSubscribe(m::Empty {}))
    }

    /// `frame.ack`.
    pub(super) fn frame_ack(self: &Arc<Self>, st: &mut State, r: m::FrameAck) -> R<Response> {
        let v = st.view_mut(&r.view_id)?;
        if v.frames.unacked == Some(r.frame_seq) {
            v.frames.unacked = None;
            v.frames.wake.notify_one();
            // REQ-LOG-005/006: how long the client took; a slow one had frames
            // coalesced meanwhile (REQ-VT-004).
            if let Some(sent) = v.frames.sent_at.take() {
                let took = sent.elapsed();
                femux_log::time("frame.ack", took);
                if took >= Duration::from_secs(1) {
                    femux_log::warn("daemon.frames", "client.lagging")
                        .view(&r.view_id)
                        .msg(format!(
                            "frame {} acked after {:.1} s",
                            r.frame_seq,
                            took.as_secs_f64()
                        ))
                        .field("frame_seq", r.frame_seq)
                        .field("ack_ms", took.as_millis() as u64)
                        .emit();
                }
            }
        }
        Ok(Response::FrameAck(m::Empty {}))
    }
}
