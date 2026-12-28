//! Requests about the server itself: notifications, plugins, debug mode, the clipboard.

use super::*;

impl Daemon {
    /// `notify.post`.
    pub(super) fn notify_post(self: &Arc<Self>, st: &mut State, r: m::NotifyPost) -> R<Response> {
        // Relayed to every subscriber; the pane's session scopes it (ADR-018 #2).
        let scope = match &r.pane_id {
            Some(p) => {
                st.pane(p)?;
                st.pane_scope(p)
            }
            None => Scope::default(),
        };
        // REQ-NOTIFY-002 needs every attached view, which only the daemon knows.
        let shown = r.pane_id.as_ref().is_some_and(|p| {
            st.views.values().any(|v| {
                st.tabs
                    .get(&v.tab)
                    .is_some_and(|t| t.visible_rects().iter().any(|(id, _)| id == p))
            })
        });
        self.emit(
            m::NotifyPosted {
                pane_id: r.pane_id,
                title: r.title,
                level: r.level.unwrap_or(m::NotifyLevel::Info),
                event: r.event,
                shown,
                ..Default::default()
            },
            scope,
        );
        Ok(Response::NotifyPost(m::Empty {}))
    }

    /// `plugin.publish`.
    pub(super) fn plugin_publish(self: &Arc<Self>, r: m::PluginPublish) -> R<Response> {
        // Relayed unread to every subscriber (ADR-020).
        self.emit(
            m::PluginData {
                plugin: r.plugin,
                data: r.data,
                ..Default::default()
            },
            Scope::default(),
        );
        Ok(Response::PluginPublish(m::Empty {}))
    }

    /// `server.debug`.
    pub(super) fn server_debug(self: &Arc<Self>, r: m::ServerDebug) -> R<Response> {
        // REQ-LOG-003 (ADR-024): set the level when asked, tell every client.
        if let Some(l) = r.level {
            let level = from_proto_level(l);
            if femux_log::set_level(level) != Some(level) {
                femux_log::info("daemon", "debug.level")
                    .msg(format!("log level set to {level}"))
                    .field("level", level.as_str())
                    .emit();
                self.emit(
                    m::ServerDebugChanged {
                        level: l,
                        ..Default::default()
                    },
                    Scope::default(),
                );
            }
        }
        Ok(Response::ServerDebug(m::ServerDebugOk {
            level: to_proto_level(femux_log::level()),
            path: femux_log::current_path()
                .unwrap_or_else(|| femux_log::path(&self.cfg.name))
                .display()
                .to_string(),
            since: femux_log::level_since(),
        }))
    }

    /// `server.stop`.
    pub(super) fn server_stop(self: &Arc<Self>, st: &mut State, r: m::ServerStop) -> R<Response> {
        // REQ-LIFE-001: without restore the panes are SIGHUPed; with it they are left to
        // the hangup the kernel sends when the daemon's PTY ends close.
        let restore = self.settings.lock().restore.enabled;
        self.exit_kills_panes.store(
            r.kill_panes || !restore,
            std::sync::atomic::Ordering::SeqCst,
        );
        st.exit_requested = true;
        Ok(Response::ServerStop(m::Empty {}))
    }

    /// `clipboard.set`.
    pub(super) fn clipboard_set(self: &Arc<Self>, r: m::ClipboardSet) -> R<Response> {
        // The daemon owns no clipboard: attached clients copy the text to their host
        // terminal when they see the event (clipboard plugin, 0.2.0). It remembers
        // the text for panes allowed to read it back (REQ-SEC-002).
        *self.last_clipboard.lock() = Some(r.text.clone());
        self.emit(
            m::ClipboardChanged {
                text: r.text,
                source: m::ClipboardSource::Client,
                pane_id: None,
                ..Default::default()
            },
            Scope::default(),
        );
        Ok(Response::ClipboardSet(m::Empty {}))
    }
}
