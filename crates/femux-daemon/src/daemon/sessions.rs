//! Requests about sessions, views and tabs.

use super::*;

impl Daemon {
    /// `session.list`.
    pub(super) fn session_list(self: &Arc<Self>, st: &mut State) -> R<Response> {
        let sessions = st
            .sessions
            .values()
            .map(|s| m::SessionSummary {
                name: s.name.clone(),
                root: s.root.to_string_lossy().into_owned(),
                tabs: s.tabs.len() as u32,
                clients: st
                    .views
                    .values()
                    .filter(|v| v.session == s.name)
                    .map(|v| v.conn)
                    .collect::<std::collections::BTreeSet<_>>()
                    .len() as u32,
                created: s.created,
                last_activity: s
                    .tabs
                    .iter()
                    .filter_map(|t| st.tabs.get(t))
                    .flat_map(|t| t.panes())
                    .filter_map(|p| st.panes.get(&p))
                    .map(|p| p.activity.load(std::sync::atomic::Ordering::Relaxed))
                    .max()
                    .unwrap_or(0)
                    .max(s.created),
            })
            .collect();
        Ok(Response::SessionList(m::SessionListOk { sessions }))
    }

    /// `session.tabs`.
    pub(super) fn session_tabs(self: &Arc<Self>, st: &mut State, r: m::SessionTabs) -> R<Response> {
        let first = st
            .session(&r.name)?
            .tabs
            .first()
            .cloned()
            .unwrap_or_default();
        let snapshot = st.snapshot(&r.name, &first)?;
        Ok(Response::SessionTabs(m::SessionTabsOk {
            tabs: snapshot.tabs,
        }))
    }

    /// `session.create`.
    pub(super) fn session_create(
        self: &Arc<Self>,
        st: &mut State,
        r: m::SessionCreate,
    ) -> R<Response> {
        if r.name.is_empty() {
            return Err(invalid("session name is empty"));
        }
        if st.sessions.contains_key(&r.name) {
            return Err(conflict(format!("session {:?} exists", r.name)));
        }
        let root = r
            .root
            .map(PathBuf::from)
            .unwrap_or_else(|| self.cfg.home.clone());
        st.sessions.insert(
            r.name.clone(),
            Session {
                name: r.name.clone(),
                root,
                created: created_now(),
                tabs: Vec::new(),
                marks: BTreeMap::new(),
                host: None,
                file: r.file.clone(),
            },
        );
        st.had_session = true;
        self.emit(
            m::SessionCreated {
                name: r.name.clone(),
                ..Default::default()
            },
            State::session_scope(&r.name),
        );
        if let Err(e) = self.create_tab(st, &r.name, None, None, None, None, false) {
            st.sessions.remove(&r.name);
            return Err(e);
        }
        Ok(Response::SessionCreate(m::SessionCreateOk { name: r.name }))
    }

    /// `session.attach`.
    pub(super) fn session_attach(
        self: &Arc<Self>,
        st: &mut State,
        conn: &ConnCtx,
        r: m::SessionAttach,
    ) -> R<Response> {
        let s = st.session(&r.name)?;
        let tab = match r.tab {
            Some(t) if s.tabs.contains(&t) => t,
            Some(t) => {
                return Err(not_found(format_args!("tab {t} in session {:?}", r.name)));
            }
            None => s.tabs.first().cloned().ok_or_else(|| not_found("tab"))?,
        };
        let caps = st.conns.get(&conn.id).and_then(|c| c.caps.clone());
        let cols = r.cols.or(caps.as_ref().map(|c| c.cols)).unwrap_or(80);
        let rows = r.rows.or(caps.as_ref().map(|c| c.rows)).unwrap_or(24);
        let view_id = new_id();
        st.views.insert(
            view_id.clone(),
            View {
                id: view_id.clone(),
                conn: conn.id,
                session: r.name.clone(),
                tab: tab.clone(),
                cols,
                rows,
                frames: FrameState::new(),
            },
        );
        if let Some(caps) = &caps {
            Self::set_session_host(st, &r.name, Some(host_caps(caps)));
        }
        self.emit(
            m::ViewAttached {
                view_id: view_id.clone(),
                session: r.name.clone(),
                ..Default::default()
            },
            State::session_scope(&r.name),
        );
        self.schedule_resize(st, &tab);
        let snapshot = st.snapshot(&r.name, &tab)?;
        Ok(Response::SessionAttach(m::SessionAttachOk {
            view_id,
            snapshot,
        }))
    }

    /// `session.rename`.
    pub(super) fn session_rename(
        self: &Arc<Self>,
        st: &mut State,
        r: m::SessionRename,
    ) -> R<Response> {
        st.session(&r.name)?;
        if r.new.is_empty() {
            return Err(invalid("session name is empty"));
        }
        if st.sessions.contains_key(&r.new) {
            return Err(conflict(format!("session {:?} exists", r.new)));
        }
        let mut s = st.sessions.remove(&r.name).unwrap();
        s.name = r.new.clone();
        st.sessions.insert(r.new.clone(), s);
        for t in st.tabs.values_mut().filter(|t| t.session == r.name) {
            t.session = r.new.clone();
        }
        for v in st.views.values_mut().filter(|v| v.session == r.name) {
            v.session = r.new.clone();
        }
        self.emit(
            m::SessionRenamed {
                name: r.name,
                new: r.new.clone(),
                ..Default::default()
            },
            State::session_scope(&r.new),
        );
        Ok(Response::SessionRename(m::Empty {}))
    }

    /// `view.resize`.
    pub(super) fn view_resize(self: &Arc<Self>, st: &mut State, r: m::ViewResize) -> R<Response> {
        let v = st.view_mut(&r.view_id)?;
        v.cols = r.cols.max(1);
        v.rows = r.rows.max(1);
        let (tab, session) = (v.tab.clone(), v.session.clone());
        self.emit(
            m::ViewResized {
                view_id: r.view_id,
                cols: r.cols,
                rows: r.rows,
                ..Default::default()
            },
            State::session_scope(&session),
        );
        self.schedule_resize(st, &tab);
        Ok(Response::ViewResize(m::Empty {}))
    }

    /// `tab.create`.
    pub(super) fn tab_create(self: &Arc<Self>, st: &mut State, r: m::TabCreate) -> R<Response> {
        let (tab_id, pane_id) = self.create_tab(
            st,
            &r.session,
            r.cwd.as_deref(),
            r.cmd,
            r.title,
            r.index,
            r.restore.unwrap_or(false),
        )?;
        Ok(Response::TabCreate(m::TabCreateOk { tab_id, pane_id }))
    }

    /// `tab.select`.
    pub(super) fn tab_select(self: &Arc<Self>, st: &mut State, r: m::TabSelect) -> R<Response> {
        let session = st.tab(&r.tab_id)?.session.clone();
        // Without a view every view of the session switches (ADR-016 #8).
        let views: Vec<String> = match &r.view_id {
            Some(v) => {
                if st.view(v)?.session != session {
                    return Err(invalid("tab is in another session"));
                }
                vec![v.clone()]
            }
            None => st
                .views
                .values()
                .filter(|v| v.session == session)
                .map(|v| v.id.clone())
                .collect(),
        };
        for view_id in views {
            let v = st.view_mut(&view_id)?;
            let old = std::mem::replace(&mut v.tab, r.tab_id.clone());
            v.frames.need_full = true;
            self.emit(
                m::TabSelected {
                    view_id,
                    tab_id: r.tab_id.clone(),
                    ..Default::default()
                },
                State::session_scope(&session),
            );
            self.schedule_resize(st, &old);
        }
        self.schedule_resize(st, &r.tab_id);
        Ok(Response::TabSelect(m::Empty {}))
    }

    /// `tab.move`.
    pub(super) fn tab_move(self: &Arc<Self>, st: &mut State, r: m::TabMove) -> R<Response> {
        let session = st.tab(&r.tab_id)?.session.clone();
        let s = st.sessions.get_mut(&session).unwrap();
        s.tabs.retain(|t| *t != r.tab_id);
        let at = (r.index as usize).min(s.tabs.len());
        s.tabs.insert(at, r.tab_id.clone());
        self.emit(
            m::TabMoved {
                tab_id: r.tab_id,
                index: at as u32,
                ..Default::default()
            },
            State::session_scope(&session),
        );
        Ok(Response::TabMove(m::Empty {}))
    }

    /// `tab.set`.
    pub(super) fn tab_set(self: &Arc<Self>, st: &mut State, r: m::TabSet) -> R<Response> {
        let tab = st.tab_mut(&r.tab_id)?;
        let floats_changed = r.floats_hidden.is_some_and(|h| h != tab.floats_hidden);
        if let Some(b) = r.broadcast {
            tab.broadcast = b;
        }
        let mut refocused = None;
        if let Some(h) = r.floats_hidden {
            tab.floats_hidden = h;
            // Focus leaves a float that is hidden.
            if h && tab.floats.iter().any(|(p, _)| *p == tab.focus)
                && let Some(first) = tab.tree.as_ref().and_then(|t| t.panes().first().cloned())
            {
                tab.focus = first.clone();
                refocused = Some(first);
            }
        }
        let (session, broadcast, floats_hidden) =
            (tab.session.clone(), tab.broadcast, tab.floats_hidden);
        self.emit(
            m::TabFlags {
                tab_id: r.tab_id.clone(),
                broadcast,
                floats_hidden,
                ..Default::default()
            },
            State::session_scope(&session),
        );
        if let Some(pane_id) = refocused {
            self.emit(
                m::LayoutFocused {
                    tab_id: r.tab_id.clone(),
                    pane_id,
                    ..Default::default()
                },
                State::session_scope(&session),
            );
        }
        if floats_changed {
            self.layout_changed(st, &r.tab_id);
        }
        Ok(Response::TabSet(m::Empty {}))
    }

    /// `tab.rename`.
    pub(super) fn tab_rename(self: &Arc<Self>, st: &mut State, r: m::TabRename) -> R<Response> {
        let tab = st.tab_mut(&r.tab_id)?;
        tab.title = Some(r.title.clone());
        let session = tab.session.clone();
        self.emit(
            m::TabRenamed {
                tab_id: r.tab_id,
                title: r.title,
                ..Default::default()
            },
            State::session_scope(&session),
        );
        Ok(Response::TabRename(m::Empty {}))
    }
}
