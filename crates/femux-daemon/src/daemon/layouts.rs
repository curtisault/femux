//! Requests about a tab's layout.

use super::*;

impl Daemon {
    /// `layout.split`.
    pub(super) fn layout_split(self: &Arc<Self>, st: &mut State, r: m::LayoutSplit) -> R<Response> {
        let tab_id = st.pane(&r.pane_id)?.tab.clone();
        let tab = st.tab(&tab_id)?;
        if !tab.tree.as_ref().is_some_and(|t| t.contains(&r.pane_id)) {
            return Err(invalid("only tiled panes can be split"));
        }
        let (dir, new_first) = match r.preselect {
            Some(d) => preselect(d),
            None => (r.dir, false),
        };
        let keep = match r.ratio {
            Some(q) => {
                Ratio::new(q.num, q.den).ok_or_else(|| invalid("ratio must be in [0, 1]"))?
            }
            None => half(),
        };
        let cwd = r
            .cwd
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(&st.pane(&r.pane_id).unwrap().cwd));
        let size = st.pane(&r.pane_id)?.size;
        let new = self.spawn_pane(st, &tab_id, &cwd, r.cmd, size)?;
        let tab = st.tabs.get_mut(&tab_id).unwrap();
        tab.tree
            .as_mut()
            .unwrap()
            .split(&r.pane_id, new.clone(), dir, keep, new_first);
        tab.focus = new.clone();
        tab.zoomed = false;
        let ev = tab.layout_event();
        let session = tab.session.clone();
        self.emit(
            m::PaneSpawned {
                pane_id: new.clone(),
                tab_id: tab_id.clone(),
                ..Default::default()
            },
            st.pane_scope(&new),
        );
        self.emit(ev, State::session_scope(&session));
        self.emit(
            m::LayoutFocused {
                tab_id: tab_id.clone(),
                pane_id: new.clone(),
                ..Default::default()
            },
            State::session_scope(&session),
        );
        self.apply_geometry(st, &tab_id);
        Ok(Response::LayoutSplit(m::LayoutSplitOk { pane_id: new }))
    }

    /// `layout.focus`.
    pub(super) fn layout_focus(self: &Arc<Self>, st: &mut State, r: m::LayoutFocus) -> R<Response> {
        // With a view, the view's tab; without one, the given pane's tab (ADR-016 #9).
        let tab_id = match (&r.view_id, &r.pane_id) {
            (Some(v), _) => st.view(v)?.tab.clone(),
            (None, Some(p)) => st.pane(p)?.tab.clone(),
            (None, None) => return Err(invalid("give a view_id or a pane_id")),
        };
        let tab = st.tab(&tab_id)?;
        let origin = match (&r.view_id, &r.pane_id) {
            (None, Some(p)) => p.clone(),
            _ => tab.focus.clone(),
        };
        let target = match (r.pane_id, r.dir) {
            (Some(p), None) => {
                if !tab.panes().contains(&p) {
                    return Err(not_found(format_args!("pane {p} in the view's tab")));
                }
                p
            }
            (_, Some(d)) => neighbor(&tab.all_rects(), &origin, d)
                .or_else(|| {
                    // The scroll strip hides panes past its edge: step along the
                    // pane order instead so they can be reached (REQ-UI-010).
                    if tab.scheme != m::Scheme::Scroll {
                        return None;
                    }
                    let order = tab.tree.as_ref()?.panes();
                    let i = order.iter().position(|p| *p == origin)?;
                    match d {
                        m::Direction::L => order.get(i + 1).cloned(),
                        m::Direction::H => i.checked_sub(1).and_then(|j| order.get(j).cloned()),
                        _ => None,
                    }
                })
                .unwrap_or_else(|| tab.focus.clone()),
            (None, None) => return Err(invalid("give a pane_id or a dir")),
        };
        let tab = st.tabs.get_mut(&tab_id).unwrap();
        tab.focus = target.clone();
        let session = tab.session.clone();
        self.emit(
            m::LayoutFocused {
                tab_id: tab_id.clone(),
                pane_id: target.clone(),
                ..Default::default()
            },
            State::session_scope(&session),
        );
        // Zoom shows the focused pane; the scroll strip follows it (REQ-UI-010).
        if tab.zoomed || tab.scheme == m::Scheme::Scroll {
            self.apply_geometry(st, &tab_id);
        }
        Ok(Response::LayoutFocus(m::LayoutFocusOk { pane_id: target }))
    }

    /// `layout.resize`.
    pub(super) fn layout_resize(
        self: &Arc<Self>,
        st: &mut State,
        r: m::LayoutResize,
    ) -> R<Response> {
        let tab_id = st.pane(&r.pane_id)?.tab.clone();
        let tab = st.tabs.get_mut(&tab_id).unwrap();
        let (area, gap) = (tab.tiled_area(), tab.gap);
        let moved = tab
            .tree
            .as_mut()
            .is_some_and(|t| t.resize(&r.pane_id, r.dir, r.delta_cells, area, gap));
        if !moved {
            return Err(invalid("no separator to move in that direction"));
        }
        self.layout_changed(st, &tab_id);
        Ok(Response::LayoutResize(m::Empty {}))
    }

    /// `layout.swap`.
    pub(super) fn layout_swap(self: &Arc<Self>, st: &mut State, r: m::LayoutSwap) -> R<Response> {
        let (ta, tb) = (st.pane(&r.a)?.tab.clone(), st.pane(&r.b)?.tab.clone());
        if ta != tb {
            return Err(invalid("panes are in different tabs"));
        }
        let tab = st.tabs.get_mut(&ta).unwrap();
        let tiled = |t: &Tab, p: &str| t.tree.as_ref().is_some_and(|n| n.contains(p));
        if !tiled(tab, &r.a) || !tiled(tab, &r.b) {
            return Err(invalid("only tiled panes can be swapped"));
        }
        tab.tree.as_mut().unwrap().swap(&r.a, &r.b);
        self.layout_changed(st, &ta);
        Ok(Response::LayoutSwap(m::Empty {}))
    }

    /// `layout.equalize`.
    pub(super) fn layout_equalize(
        self: &Arc<Self>,
        st: &mut State,
        r: m::LayoutEqualize,
    ) -> R<Response> {
        let tab = st.tab_mut(&r.tab_id)?;
        if let Some(t) = tab.tree.as_mut() {
            t.equalize();
        }
        self.layout_changed(st, &r.tab_id);
        Ok(Response::LayoutEqualize(m::Empty {}))
    }

    /// `layout.rotate`.
    pub(super) fn layout_rotate(
        self: &Arc<Self>,
        st: &mut State,
        r: m::LayoutRotate,
    ) -> R<Response> {
        let tab_id = st.pane(&r.pane_id)?.tab.clone();
        let tab = st.tabs.get_mut(&tab_id).unwrap();
        if !tab.tree.as_mut().is_some_and(|t| t.rotate(&r.pane_id)) {
            return Err(invalid("pane is not in a split"));
        }
        self.layout_changed(st, &tab_id);
        Ok(Response::LayoutRotate(m::Empty {}))
    }

    /// `layout.zoom`.
    pub(super) fn layout_zoom(self: &Arc<Self>, st: &mut State, r: m::LayoutZoom) -> R<Response> {
        let tab = st.tab_mut(&r.tab_id)?;
        tab.zoomed = r.on.unwrap_or(!tab.zoomed);
        let zoomed = tab.zoomed;
        self.layout_changed(st, &r.tab_id);
        Ok(Response::LayoutZoom(m::LayoutZoomOk { zoomed }))
    }

    /// `layout.float`.
    pub(super) fn layout_float(self: &Arc<Self>, st: &mut State, r: m::LayoutFloat) -> R<Response> {
        let tab_id = st.pane(&r.pane_id)?.tab.clone();
        let tab = st.tabs.get_mut(&tab_id).unwrap();
        if let Some((_, rect)) = tab.floats.iter_mut().find(|(p, _)| *p == r.pane_id) {
            // Already floating: `rect` moves or resizes it (REQ-UI-011 mouse drags).
            if let Some(new) = &r.rect {
                *rect = Rect::from(new);
            }
            self.layout_changed(st, &tab_id);
            return Ok(Response::LayoutFloat(m::Empty {}));
        }
        let tree = tab
            .tree
            .take()
            .ok_or_else(|| invalid("tab has no tiled panes"))?;
        if !tree.contains(&r.pane_id) || tree.panes().len() == 1 {
            tab.tree = Some(tree);
            return Err(invalid("pane is not tiled, or is the last tiled pane"));
        }
        tab.tree = tree.remove(&r.pane_id);
        let (w, h) = tab.size;
        let rect = r.rect.as_ref().map(Rect::from).unwrap_or(Rect {
            x: w / 6,
            y: h / 6,
            w: (w * 2 / 3).max(1),
            h: (h * 2 / 3).max(1),
        });
        tab.floats.push((r.pane_id.clone(), rect));
        self.layout_changed(st, &tab_id);
        Ok(Response::LayoutFloat(m::Empty {}))
    }

    /// `layout.tile`.
    pub(super) fn layout_tile(self: &Arc<Self>, st: &mut State, r: m::LayoutTile) -> R<Response> {
        let tab_id = st.pane(&r.pane_id)?.tab.clone();
        let tab = st.tabs.get_mut(&tab_id).unwrap();
        let Some(i) = tab.floats.iter().position(|(p, _)| *p == r.pane_id) else {
            return Err(invalid("pane is not floating"));
        };
        tab.floats.remove(i);
        let anchor = tab.tree.as_ref().map(|t| {
            if t.contains(&tab.focus) {
                tab.focus.clone()
            } else {
                t.panes()[0].clone()
            }
        });
        match (tab.tree.as_mut(), anchor) {
            (Some(t), Some(a)) => {
                t.split(&a, r.pane_id.clone(), SplitDir::H, half(), false);
            }
            _ => tab.tree = Some(Node::Pane(r.pane_id.clone())),
        }
        self.layout_changed(st, &tab_id);
        Ok(Response::LayoutTile(m::Empty {}))
    }

    /// `layout.get`.
    pub(super) fn layout_get(self: &Arc<Self>, st: &mut State, r: m::LayoutGet) -> R<Response> {
        let tab = st.tab(&r.tab_id)?;
        Ok(Response::LayoutGet(m::LayoutGetOk {
            tree: tab.tree.as_ref().map(Node::to_proto).unwrap_or_default(),
            floats: tab.floats_proto(),
        }))
    }

    /// `layout.apply`.
    pub(super) fn layout_apply(self: &Arc<Self>, st: &mut State, r: m::LayoutApply) -> R<Response> {
        let tab = st.tab(&r.tab_id)?;
        let tree = Node::from_proto(&r.tree).map_err(invalid)?;
        let floats: Vec<(PaneId, Rect)> = r
            .floats
            .unwrap_or_default()
            .iter()
            .map(|f| (f.id.clone(), Rect::from(&f.rect)))
            .collect();
        let mut want: Vec<PaneId> = tree.panes();
        want.extend(floats.iter().map(|(p, _)| p.clone()));
        let mut have = tab.panes();
        want.sort();
        have.sort();
        if want != have {
            return Err(invalid("the layout must contain exactly the tab's panes"));
        }
        let tab = st.tabs.get_mut(&r.tab_id).unwrap();
        tab.tree = Some(tree);
        tab.floats = floats;
        self.layout_changed(st, &r.tab_id);
        Ok(Response::LayoutApply(m::Empty {}))
    }
}
