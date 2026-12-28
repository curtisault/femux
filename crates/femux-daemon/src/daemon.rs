//! The daemon core: configuration, pane processes and the request handlers.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use femux_proto::msg::{self as m, Response, SplitDir};
use femux_proto::{Request, feature_of};
use femux_vt::{HostCaps, Terminal};
use nix::sys::signal::Signal;
use tokio::sync::{Notify, mpsc, watch};

use crate::bus::{Bus, Scope};
use crate::frames::FrameState;
use crate::layout::{Node, PaneId, Ratio, Rect, neighbor};
use crate::pty::{self, SpawnSpec};
use crate::state::*;

/// A pane terminal shared between its reader task and the request handlers.
pub type SharedTerminal = Arc<Mutex<Terminal>>;

/// Daemon configuration.
#[derive(Debug, Clone)]
pub struct Config {
    /// Server name (`[daemon] name`).
    pub name: String,
    pub socket: PathBuf,
    pub shell: String,
    /// Start shells as login shells (`-sh` argv0).
    pub login_shell: bool,
    /// `TERM` for new panes (REQ-PTY-007).
    pub term: String,
    pub scrollback_lines: usize,
    pub keep_alive: bool,
    pub resize_debounce: Duration,
    pub events_buffer: usize,
    pub events_replay: usize,
    pub home: PathBuf,
    /// Extra environment for every pane (tests use it to pin PS1 etc.).
    pub env: Vec<(String, String)>,
    /// The store (REQ-STORE-001); `None` keeps no state on disk.
    pub db: Option<PathBuf>,
    /// `[restore]` (REQ-STORE-004..006).
    pub restore: femux_config::Restore,
    /// `[env] allow`: what of a pane's environment is persisted (REQ-PTY-006).
    pub env_allow: Vec<String>,
    /// `[clipboard] read_allow`: foreground commands whose clipboard reads are served
    /// (REQ-SEC-002).
    pub read_allow: Vec<String>,
    /// `[terminal] passthrough`: forward DCS sequences to clients (REQ-SEC-004).
    pub passthrough: bool,
    /// The config file `server.reload` re-reads (ADR-013, ADR-017 #3).
    pub config_path: Option<PathBuf>,
    /// `[layout] gaps` and `scheme`: new tabs start with them.
    pub gaps: u16,
    pub scheme: m::Scheme,
    /// REQ-STORE-003: snapshot this long after a layout change, and this often while dirty.
    pub snapshot_debounce: Duration,
    pub snapshot_interval: Duration,
    /// `[debug] level`, which `server.reload` re-applies when it changes (REQ-LOG-003).
    pub log_level: femux_config::LogLevel,
    /// `[debug] metrics_interval_ms` (REQ-LOG-006).
    pub metrics_interval: Duration,
}

impl Config {
    pub fn new(name: &str) -> Config {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| "/".into());
        Config {
            name: name.to_owned(),
            socket: femux_proto::socket_path(name),
            shell: std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into()),
            login_shell: true,
            term: "xterm-256color".into(),
            scrollback_lines: 10_000,
            keep_alive: false,
            resize_debounce: Duration::from_millis(50),
            events_buffer: 4096,
            events_replay: 1000,
            home,
            env: Vec::new(),
            db: None,
            restore: femux_config::Restore::default(),
            env_allow: pty::default_env_allow(),
            read_allow: Vec::new(),
            passthrough: false,
            config_path: None,
            gaps: 0,
            scheme: m::Scheme::Bsp,
            snapshot_debounce: Duration::from_millis(500),
            snapshot_interval: Duration::from_secs(30),
            log_level: femux_config::LogLevel::Warn,
            metrics_interval: Duration::from_secs(10),
        }
    }
}

/// Message families this daemon serves (REQ-PROTO-020).
pub const SERVED: &[&str] = &[
    "clipboard",
    "events",
    "frame",
    "layout",
    "notify",
    "image",
    "pane",
    "plugin",
    "scrollback",
    "server",
    "session",
    "store",
    "tab",
    "view",
];

/// `[layout] scheme` as the protocol names it.
pub fn scheme(s: femux_config::Scheme) -> m::Scheme {
    match s {
        femux_config::Scheme::Bsp => m::Scheme::Bsp,
        femux_config::Scheme::Master => m::Scheme::Master,
        femux_config::Scheme::Scroll => m::Scheme::Scroll,
    }
}

/// What `server.reload` can change while running (ADR-013).
#[derive(Debug, Clone)]
pub struct Settings {
    pub keep_alive: bool,
    /// For panes created from now on.
    pub scrollback_lines: usize,
    pub restore: femux_config::Restore,
    pub env_allow: Vec<String>,
    pub read_allow: Vec<String>,
    /// `[layout] gaps` for every tab; `scheme` for new tabs.
    pub gaps: u16,
    pub scheme: m::Scheme,
    /// `[debug] level` as last read (REQ-LOG-003).
    pub log_level: femux_config::LogLevel,
}

/// How dirty the saved state is (REQ-STORE-003).
pub const CLEAN: u8 = 0;
/// Changed; snapshot on the next periodic tick.
pub const DIRTY: u8 = 1;
/// The layout changed; snapshot after the debounce.
pub const LAYOUT: u8 = 2;

pub struct Daemon {
    pub cfg: Config,
    pub settings: Mutex<Settings>,
    pub store: Arc<Mutex<Option<crate::store::Store>>>,
    /// [`CLEAN`], [`DIRTY`] or [`LAYOUT`].
    pub store_dirty: std::sync::atomic::AtomicU8,
    pub store_kick: Notify,
    /// The exit snapshot was already taken (SIGTERM takes it before panes can die).
    pub exit_snapshot_done: std::sync::atomic::AtomicBool,
    /// Whether exiting SIGHUPs the panes (REQ-LIFE-001).
    pub exit_kills_panes: std::sync::atomic::AtomicBool,
    pub state: Mutex<State>,
    pub bus: Mutex<Bus>,
    /// Bumped whenever something visible may have changed; frame pumps watch it.
    pub epoch: watch::Sender<u64>,
    pub resize_kick: Notify,
    pub shutdown: watch::Sender<bool>,
    pub started: Instant,
    /// Compressed images and shared memory objects handed to clients (`image.read`).
    pub images: crate::images::Shared,
    /// The newest clipboard text seen (`clipboard.set` or a pane's write): what an allowed
    /// clipboard read from a pane gets (REQ-SEC-002).
    pub last_clipboard: Mutex<Option<String>>,
    /// `[terminal] passthrough` as it stands; `femux reload` changes it (REQ-SEC-004).
    pub passthrough: std::sync::atomic::AtomicBool,
}

/// Per-connection context passed to handlers.
pub struct ConnCtx {
    pub id: u64,
    pub features: Vec<String>,
    /// Set by a request that ends the daemon; the connection signals shutdown only after
    /// that request's reply has been written.
    pub exit: std::cell::Cell<bool>,
}

fn host_caps(t: &m::TermCaps) -> HostCaps {
    let d = HostCaps::default();
    HostCaps {
        fg: t.fg.map_or(d.fg, |[r, g, b]| (r, g, b)),
        bg: t.bg.map_or(d.bg, |[r, g, b]| (r, g, b)),
        cursor: t.cursor.map(|[r, g, b]| (r, g, b)),
        images: t.kitty_graphics,
        cell_px: match (t.cell_w, t.cell_h) {
            (Some(w), Some(h)) if w > 0 && h > 0 => Some((w as u32, h as u32)),
            _ => None,
        },
    }
}

fn keymods(mods: &[m::Mod]) -> femux_vt::Mods {
    let mut out = femux_vt::Mods::default();
    for md in mods {
        match md {
            m::Mod::Shift => out.shift = true,
            m::Mod::Ctrl => out.ctrl = true,
            m::Mod::Alt => out.alt = true,
            m::Mod::Super => out.super_ = true,
        }
    }
    out
}

/// Input events as the bytes `vt`'s program expects (its keyboard, mouse and paste modes).
fn encode_input(vt: &mut Terminal, events: &[m::InputEvent]) -> R<Vec<u8>> {
    let mut out = Vec::new();
    for e in events {
        let bytes = match e {
            m::InputEvent::KeyEvent(k) => vt.encode_key(&femux_vt::Key {
                name: &k.key,
                mods: keymods(&k.mods),
                text: k.text.as_deref(),
                action: match k.event {
                    m::KeyEventKind::Press => femux_vt::KeyAction::Press,
                    m::KeyEventKind::Repeat => femux_vt::KeyAction::Repeat,
                    m::KeyEventKind::Release => femux_vt::KeyAction::Release,
                },
            }),
            m::InputEvent::MouseEvent(e) => vt.encode_mouse(&femux_vt::MouseInput {
                x: e.x,
                y: e.y,
                button: e.button.map(|b| match b {
                    m::MouseButton::Left => femux_vt::MouseButton::Left,
                    m::MouseButton::Middle => femux_vt::MouseButton::Middle,
                    m::MouseButton::Right => femux_vt::MouseButton::Right,
                }),
                mods: keymods(&e.mods),
                action: match e.event {
                    m::MouseEventKind::Press => femux_vt::MouseAction::Press,
                    m::MouseEventKind::Release => femux_vt::MouseAction::Release,
                    m::MouseEventKind::Move => femux_vt::MouseAction::Move,
                    m::MouseEventKind::WheelUp => femux_vt::MouseAction::WheelUp,
                    m::MouseEventKind::WheelDown => femux_vt::MouseAction::WheelDown,
                },
            }),
            m::InputEvent::Paste(p) => vt.encode_paste(&p.text),
        };
        out.extend(bytes.map_err(|e| (m::ErrorCode::Internal, e.to_string()))?);
    }
    Ok(out)
}

/// Strips a `file://host` prefix from an OSC 7 URL.
fn osc7_path(url: &str) -> String {
    match url.strip_prefix("file://") {
        Some(rest) => rest
            .find('/')
            .map_or(rest.to_owned(), |i| rest[i..].to_owned()),
        None => url.to_owned(),
    }
}

impl Daemon {
    pub fn new(cfg: Config) -> Arc<Daemon> {
        let passthrough = cfg.passthrough;
        let bus = Bus::new(cfg.events_buffer, cfg.events_replay);
        let settings = Settings {
            keep_alive: cfg.keep_alive,
            scrollback_lines: cfg.scrollback_lines,
            restore: cfg.restore.clone(),
            env_allow: cfg.env_allow.clone(),
            read_allow: cfg.read_allow.clone(),
            gaps: cfg.gaps,
            scheme: cfg.scheme,
            log_level: cfg.log_level,
        };
        Arc::new(Daemon {
            cfg,
            settings: Mutex::new(settings),
            store: Arc::new(Mutex::new(None)),
            store_dirty: std::sync::atomic::AtomicU8::new(CLEAN),
            store_kick: Notify::new(),
            exit_snapshot_done: std::sync::atomic::AtomicBool::new(false),
            exit_kills_panes: std::sync::atomic::AtomicBool::new(true),
            state: Mutex::new(State::default()),
            bus: Mutex::new(bus),
            epoch: watch::channel(0).0,
            resize_kick: Notify::new(),
            shutdown: watch::channel(false).0,
            started: Instant::now(),
            images: crate::images::Shared::default(),
            last_clipboard: Mutex::new(None),
            passthrough: std::sync::atomic::AtomicBool::new(passthrough),
        })
    }

    pub fn dirty(&self) {
        self.epoch.send_modify(|e| *e += 1);
    }

    pub(crate) fn emit(&self, e: impl Into<femux_proto::Event>, scope: Scope) {
        let e = e.into();
        self.mark_dirty(match e.kind() {
            "session.created" | "session.renamed" | "session.closed" | "tab.created"
            | "tab.closed" | "tab.moved" | "tab.renamed" | "layout.changed" | "layout.focused"
            | "pane.spawned" | "pane.exited" | "pane.marked" => LAYOUT,
            "pane.cwd_changed" | "pane.meta_changed" => DIRTY,
            _ => CLEAN,
        });
        emit(&self.bus, e, scope);
    }

    /// Records a change to the saved state (REQ-STORE-003).
    pub(crate) fn mark_dirty(&self, level: u8) {
        if level == CLEAN {
            return;
        }
        let was = self
            .store_dirty
            .fetch_max(level, std::sync::atomic::Ordering::SeqCst);
        if level == LAYOUT && was < LAYOUT {
            self.store_kick.notify_one();
        }
    }

    // ---------------------------------------------------------------- panes

    fn pane_env(&self, pane: &str) -> Vec<(String, String)> {
        let mut env = vec![
            ("TERM".into(), self.cfg.term.clone()),
            ("TERM_PROGRAM".into(), "femux".into()),
            (
                "TERM_PROGRAM_VERSION".into(),
                env!("CARGO_PKG_VERSION").into(),
            ),
            ("FEMUX_PANE".into(), pane.to_owned()),
            (
                "FEMUX_SOCKET".into(),
                self.cfg.socket.to_string_lossy().into_owned(),
            ),
        ];
        env.extend(self.cfg.env.iter().cloned());
        env
    }

    /// The environment a pane's process sees, filtered by `[env] allow` for persistence.
    fn saved_env(&self, env: &[(String, String)]) -> BTreeMap<String, String> {
        let allow = self.settings.lock().unwrap().env_allow.clone();
        // Not `vars()`, which panics on a variable that is not UTF-8. The store keeps text, so
        // such a variable is not saved; the pane itself inherits it.
        let mut all: Vec<(String, String)> = std::env::vars_os()
            .filter_map(|(k, v)| Some((k.into_string().ok()?, v.into_string().ok()?)))
            .collect();
        all.extend(env.iter().cloned());
        pty::filter_env(&all, &allow).into_iter().cloned().collect()
    }

    /// Spawns a pane process in `tab` and registers the pane (REQ-PTY-001, REQ-PTY-007).
    fn spawn_pane(
        self: &Arc<Self>,
        st: &mut State,
        tab: &str,
        cwd: &Path,
        cmd: Option<String>,
        size: (u16, u16),
    ) -> R<PaneId> {
        self.spawn_pane_with(st, tab, cwd, cmd, size, SpawnOpts::default())
    }

    /// Spawns a pane with restore-related options (REQ-STORE-004..006, REQ-PTY-005).
    pub(crate) fn spawn_pane_with(
        self: &Arc<Self>,
        st: &mut State,
        tab: &str,
        cwd: &Path,
        cmd: Option<String>,
        size: (u16, u16),
        opts: SpawnOpts,
    ) -> R<PaneId> {
        let id = opts.id.clone().unwrap_or_else(new_id);
        let scrollback_lines = self.settings.lock().unwrap().scrollback_lines;
        let host = st
            .tabs
            .get(tab)
            .and_then(|t| st.sessions.get(&t.session))
            .and_then(|s| s.host.clone());
        let mut vt = Terminal::new(size.0, size.1, scrollback_lines)
            .map_err(|e| (m::ErrorCode::Internal, e.to_string()))?;
        vt.set_host(&host.unwrap_or_default())
            .map_err(|e| (m::ErrorCode::Internal, e.to_string()))?;
        if let Some(history) = &opts.history {
            // The pane's last lines from before the restart (REQ-STORE-006).
            vt.write(history);
            let _ = vt.sync();
        }
        let cwd = if cwd.is_dir() {
            cwd.to_path_buf()
        } else {
            self.cfg.home.clone()
        };
        let pane = Pane {
            id: id.clone(),
            tab: tab.to_owned(),
            vt: Arc::new(Mutex::new(vt)),
            input: mpsc::unbounded_channel().0,
            master: Arc::new(placeholder_fd()?),
            pid: 0,
            spawn_gen: 0,
            size,
            cmd,
            title: String::new(),
            osc_cwd: None,
            cwd: cwd.to_string_lossy().into_owned(),
            fg_pid: 0,
            fg_cmd: String::new(),
            meta: opts.meta,
            tasks: Vec::new(),
            resizes: 0,
            restore: opts.restore,
            restored: opts.restored,
            extra_env: opts.extra_env,
            saved_env: BTreeMap::new(),
            activity: Arc::default(),
            output: Arc::default(),
            bytes_read: Arc::default(),
        };
        st.panes.insert(id.clone(), pane);
        if femux_log::enabled(femux_log::Level::Info) {
            let p = &st.panes[&id];
            // REQ-LOG-004: the program's name, never its arguments.
            let program = femux_log::program(p.cmd.as_deref().unwrap_or(&self.cfg.shell));
            femux_log::info("daemon.pty", "pane.spawn")
                .pane(&id)
                .tab(tab)
                .msg(format!("pane spawned: {program}"))
                .field("program", program)
                .field("cwd", p.cwd.clone())
                .field("cols", size.0)
                .field("rows", size.1)
                .field("restored", p.restored)
                .emit();
        }
        match opts.delay {
            // Staggered re-runs start later (REQ-STORE-005).
            Some(d) if !d.is_zero() => {
                let me = self.clone();
                let pid = id.clone();
                tokio::spawn(async move {
                    tokio::time::sleep(d).await;
                    let mut st = me.state.lock().unwrap();
                    if st.panes.get(&pid).is_some_and(|p| p.pid == 0) {
                        let _ = me.start_process(&mut st, &pid);
                    }
                    drop(st);
                    me.dirty();
                });
            }
            _ => self.start_process(st, &id)?,
        }
        Ok(id)
    }

    /// (Re)starts the process of an existing pane and its I/O tasks.
    pub(crate) fn start_process(self: &Arc<Self>, st: &mut State, id: &str) -> R<()> {
        let mut env = self.pane_env(id);
        env.extend(
            st.panes
                .get(id)
                .map(|p| p.extra_env.clone())
                .unwrap_or_default(),
        );
        let saved_env = self.saved_env(&env);
        let pane = st.panes.get_mut(id).ok_or_else(|| not_found("pane"))?;
        pane.saved_env = saved_env;
        let spec = SpawnSpec {
            shell: &self.cfg.shell,
            cmd: pane.cmd.as_deref(),
            login: self.cfg.login_shell,
            cwd: Path::new(&pane.cwd),
            env,
            cols: pane.size.0,
            rows: pane.size.1,
            cell_px: pane.vt.lock().unwrap().cell_px(),
        };
        let spawned = pty::spawn(&spec)
            .map_err(|e| (m::ErrorCode::Internal, format!("spawn failed: {e}")))?;
        for t in pane.tasks.drain(..) {
            t.abort();
        }
        pane.spawn_gen += 1;
        pane.pid = spawned.pid;
        pane.fg_pid = spawned.pid;
        pane.fg_cmd = pty::proc_name(spawned.pid).unwrap_or_default();
        let master = Arc::new(spawned.master);
        pane.master = master.clone();
        let (tx, rx) = mpsc::unbounded_channel();
        pane.input = tx.clone();
        let vt = pane.vt.clone();
        let spawn_gen = pane.spawn_gen;
        let id = id.to_owned();
        let me = self.clone();
        pane.tasks.push(tokio::spawn(reader(
            me.clone(),
            id.clone(),
            master.clone(),
            vt,
            tx,
            Clocks {
                activity: pane.activity.clone(),
                output: pane.output.clone(),
                bytes_read: pane.bytes_read.clone(),
            },
        )));
        pane.tasks.push(tokio::spawn(writer(master.clone(), rx)));
        pane.tasks
            .push(tokio::spawn(poller(me.clone(), id.clone(), master)));
        let mut child = spawned.child;
        // The waiter is not aborted with the other tasks: it reaps the process.
        tokio::spawn(async move {
            let code = match child.wait().await {
                Ok(s) => s.code().unwrap_or_else(|| {
                    use std::os::unix::process::ExitStatusExt;
                    128 + s.signal().unwrap_or(0)
                }),
                Err(_) => -1,
            };
            me.pane_exited(&id, spawn_gen, code);
        });
        Ok(())
    }

    /// Kills a pane's process group and stops its tasks.
    fn kill_pane(pane: &mut Pane) {
        for t in pane.tasks.drain(..) {
            t.abort();
        }
        if pane.pid != 0 {
            let _ = pty::signal_group(pane.pid, Signal::SIGHUP);
        }
    }

    fn pane_exited(self: &Arc<Self>, id: &str, spawn_gen: u64, code: i32) {
        let mut st = self.state.lock().unwrap();
        if st.panes.get(id).is_none_or(|p| p.spawn_gen != spawn_gen) {
            return;
        }
        let scope = st.pane_scope(id);
        self.emit(
            m::PaneExited {
                pane_id: id.to_owned(),
                code,
                ..Default::default()
            },
            scope,
        );
        self.remove_pane(&mut st, id);
        // The last pane's process exited: no request waits on a reply, so exit now.
        if std::mem::take(&mut st.exit_requested) {
            self.shutdown.send_replace(true);
        }
        drop(st);
        self.dirty();
    }

    /// Removes a pane from its tab; closes the tab and session when they become empty.
    fn remove_pane(self: &Arc<Self>, st: &mut State, id: &str) {
        let Some(mut pane) = st.panes.remove(id) else {
            return;
        };
        // REQ-LOG-005: a closed pane ends without pane.exited; say so here.
        femux_log::info("daemon.pty", "pane.exit")
            .pane(id)
            .tab(&pane.tab)
            .msg("pane closed")
            .field("closed", true)
            .emit();
        Self::kill_pane(&mut pane);
        let tab_id = pane.tab.clone();
        let Some(tab) = st.tabs.get_mut(&tab_id) else {
            return;
        };
        tab.tree = tab.tree.take().and_then(|t| t.remove(id));
        tab.floats.retain(|(p, _)| p != id);
        let session = tab.session.clone();
        for s in st.sessions.values_mut() {
            s.marks.retain(|_, p| p != id);
        }
        let remaining = st.tabs[&tab_id].panes();
        if remaining.is_empty() {
            self.close_tab(st, &tab_id);
            return;
        }
        let tab = st.tabs.get_mut(&tab_id).unwrap();
        let refocus = tab.focus == id;
        if refocus {
            tab.focus = remaining[0].clone();
            tab.zoomed = false;
        }
        let ev = tab.layout_event();
        self.emit(ev, State::session_scope(&session));
        if refocus {
            let focus = st.tabs[&tab_id].focus.clone();
            self.emit(
                m::LayoutFocused {
                    tab_id: tab_id.clone(),
                    pane_id: focus,
                    ..Default::default()
                },
                State::session_scope(&session),
            );
        }
        self.apply_geometry(st, &tab_id);
    }

    fn close_tab(self: &Arc<Self>, st: &mut State, tab_id: &str) {
        let Some(tab) = st.tabs.remove(tab_id) else {
            return;
        };
        for p in tab.panes() {
            if let Some(mut pane) = st.panes.remove(&p) {
                Self::kill_pane(&mut pane);
            }
        }
        let name = tab.session.clone();
        let Some(session) = st.sessions.get_mut(&name) else {
            return;
        };
        session.tabs.retain(|t| t != tab_id);
        let next = session.tabs.first().cloned();
        self.emit(
            m::TabClosed {
                session: name.clone(),
                tab_id: tab_id.to_owned(),
                ..Default::default()
            },
            State::session_scope(&name),
        );
        match next {
            Some(next) => {
                for v in st.views.values_mut().filter(|v| v.tab == tab_id) {
                    v.tab = next.clone();
                    v.frames.need_full = true;
                }
                self.schedule_resize(st, &next);
            }
            None => self.close_session(st, &name),
        }
    }

    fn close_session(self: &Arc<Self>, st: &mut State, name: &str) {
        let Some(session) = st.sessions.remove(name) else {
            return;
        };
        for t in session.tabs {
            if let Some(tab) = st.tabs.remove(&t) {
                for p in tab.panes() {
                    if let Some(mut pane) = st.panes.remove(&p) {
                        Self::kill_pane(&mut pane);
                    }
                }
            }
        }
        let gone: Vec<String> = st
            .views
            .values()
            .filter(|v| v.session == name)
            .map(|v| v.id.clone())
            .collect();
        for v in gone {
            st.views.remove(&v);
            self.emit(
                m::ViewDetached {
                    view_id: v,
                    session: name.to_owned(),
                    ..Default::default()
                },
                State::session_scope(name),
            );
        }
        self.emit(
            m::SessionClosed {
                name: name.to_owned(),
                ..Default::default()
            },
            State::session_scope(name),
        );
        // REQ-LIFE-002: exit with the last session unless keep_alive.
        if st.sessions.is_empty() && st.had_session && !self.settings.lock().unwrap().keep_alive {
            st.exit_requested = true;
        }
    }

    // The arguments are tab.create's fields, one for one.
    #[allow(clippy::too_many_arguments)]
    fn create_tab(
        self: &Arc<Self>,
        st: &mut State,
        session: &str,
        cwd: Option<&str>,
        cmd: Option<String>,
        title: Option<String>,
        index: Option<u32>,
        restore: bool,
    ) -> R<(String, String)> {
        let s = st.session(session)?;
        let cwd = cwd.map(PathBuf::from).unwrap_or_else(|| s.root.clone());
        let size = s
            .tabs
            .first()
            .and_then(|t| st.tabs.get(t))
            .map_or((80, 24), |t| t.size);
        let tab_id = new_id();
        let (gap, scheme) = {
            let s = self.settings.lock().unwrap();
            (s.gaps, s.scheme)
        };
        st.tabs.insert(
            tab_id.clone(),
            Tab {
                id: tab_id.clone(),
                session: session.to_owned(),
                title,
                tree: None,
                floats: Vec::new(),
                zoomed: false,
                focus: String::new(),
                scheme,
                size,
                rects: Vec::new(),
                layout_gen: 0,
                gap,
                broadcast: false,
                floats_hidden: false,
            },
        );
        let opts = SpawnOpts {
            restore,
            ..Default::default()
        };
        let pane = match self.spawn_pane_with(st, &tab_id, &cwd, cmd, size, opts) {
            Ok(p) => p,
            Err(e) => {
                st.tabs.remove(&tab_id);
                return Err(e);
            }
        };
        let tab = st.tabs.get_mut(&tab_id).unwrap();
        tab.tree = Some(Node::Pane(pane.clone()));
        tab.focus = pane.clone();
        let s = st.sessions.get_mut(session).unwrap();
        let at = index.map_or(s.tabs.len(), |i| (i as usize).min(s.tabs.len()));
        s.tabs.insert(at, tab_id.clone());
        let scope = State::session_scope(session);
        self.emit(
            m::TabCreated {
                session: session.to_owned(),
                tab_id: tab_id.clone(),
                index: at as u32,
                ..Default::default()
            },
            scope.clone(),
        );
        self.emit(
            m::PaneSpawned {
                pane_id: pane.clone(),
                tab_id: tab_id.clone(),
                ..Default::default()
            },
            st.pane_scope(&pane),
        );
        self.apply_geometry(st, &tab_id);
        Ok((tab_id, pane))
    }

    // ---------------------------------------------------------------- geometry

    /// Resizes every pane of `tab` to its rectangle; bumps the tab's gen if anything moved.
    pub fn apply_geometry(&self, st: &mut State, tab_id: &str) {
        let Some(tab) = st.tabs.get_mut(tab_id) else {
            return;
        };
        let mut sizes = tab.all_rects();
        if tab.zoomed {
            let area = tab.area();
            for (p, r) in &mut sizes {
                if *p == tab.focus {
                    *r = area;
                }
            }
        }
        let visible = tab.visible_rects();
        if visible != tab.rects {
            tab.rects = visible;
            tab.layout_gen += 1;
        }
        for (p, r) in sizes {
            let Some(pane) = st.panes.get_mut(&p) else {
                continue;
            };
            let size = (r.w.max(1), r.h.max(1));
            if pane.size == size {
                continue;
            }
            femux_log::debug("daemon.pty", "pane.resize")
                .pane(&p)
                .msg(format!(
                    "{}×{} → {}×{}",
                    pane.size.0, pane.size.1, size.0, size.1
                ))
                .field("cols", size.0)
                .field("rows", size.1)
                .emit();
            pane.size = size;
            pane.resizes += 1;
            let mut vt = pane.vt.lock().unwrap();
            let _ = pty::resize(pane.master.as_ref(), size.0, size.1, vt.cell_px());
            let _ = vt.resize(size.0, size.1);
            let _ = vt.sync();
        }
    }

    /// Debounces a viewer-driven size change of `tab` (REQ-VIEW-004).
    pub fn schedule_resize(&self, st: &mut State, tab: &str) {
        st.pending_resize
            .insert(tab.to_owned(), Instant::now() + self.cfg.resize_debounce);
        self.resize_kick.notify_one();
    }

    /// Applies due debounced resizes; returns the next deadline.
    pub fn run_resizes(&self) -> Option<Instant> {
        let mut st = self.state.lock().unwrap();
        let now = Instant::now();
        let due: Vec<String> = st
            .pending_resize
            .iter()
            .filter(|(_, d)| **d <= now)
            .map(|(t, _)| t.clone())
            .collect();
        let mut changed = false;
        for t in due {
            st.pending_resize.remove(&t);
            let Some(size) = st.viewer_size(&t) else {
                continue;
            };
            let Some(tab) = st.tabs.get_mut(&t) else {
                continue;
            };
            if tab.size != size {
                tab.size = size;
                self.apply_geometry(&mut st, &t);
                changed = true;
            }
        }
        let next = st.pending_resize.values().min().copied();
        drop(st);
        if changed {
            self.dirty();
        }
        next
    }

    /// Sets the host terminal of a session's panes (REQ-QRY-002).
    fn set_session_host(st: &mut State, session: &str, host: Option<HostCaps>) {
        let Some(s) = st.sessions.get_mut(session) else {
            return;
        };
        s.host = host.clone();
        let caps = host.unwrap_or_default();
        let tabs = s.tabs.clone();
        for t in tabs {
            let Some(tab) = st.tabs.get(&t) else { continue };
            for p in tab.panes() {
                if let Some(pane) = st.panes.get(&p) {
                    let mut vt = pane.vt.lock().unwrap();
                    let before = vt.cell_px();
                    let _ = vt.set_host(&caps);
                    // Programs read the pixel size from the pty (kitten icat): keep it true.
                    if vt.cell_px() != before {
                        let _ = pty::resize(
                            pane.master.as_ref(),
                            pane.size.0,
                            pane.size.1,
                            vt.cell_px(),
                        );
                    }
                }
            }
        }
    }

    // ---------------------------------------------------------------- connections

    pub fn conn_closed(self: &Arc<Self>, conn: u64) {
        let mut st = self.state.lock().unwrap();
        st.conns.remove(&conn);
        femux_log::debug("daemon.server", "client.disconnect")
            .msg(format!("connection {conn} closed"))
            .field("conn", conn)
            .emit();
        let views: Vec<String> = st
            .views
            .values()
            .filter(|v| v.conn == conn)
            .map(|v| v.id.clone())
            .collect();
        for v in views {
            self.detach(&mut st, &v);
        }
        drop(st);
        self.dirty();
    }

    fn detach(self: &Arc<Self>, st: &mut State, view_id: &str) {
        let Some(view) = st.views.remove(view_id) else {
            return;
        };
        self.emit(
            m::ViewDetached {
                view_id: view.id.clone(),
                session: view.session.clone(),
                ..Default::default()
            },
            State::session_scope(&view.session),
        );
        if !st.views.values().any(|v| v.session == view.session) {
            Self::set_session_host(st, &view.session, None);
        }
        self.schedule_resize(st, &view.tab);
    }

    // ---------------------------------------------------------------- requests

    /// Handles one request (after the handshake). Mutations emit their event after applying.
    pub fn handle(self: &Arc<Self>, conn: &ConnCtx, req: Request) -> R<Response> {
        let kind = req.kind();
        if !SERVED.contains(&feature_of(kind))
            || !conn.features.iter().any(|f| f == feature_of(kind))
        {
            return Err((
                m::ErrorCode::FeatureMissing,
                format!("feature {:?} is not available", feature_of(kind)),
            ));
        }
        // Requests that do I/O without the state lock.
        match req {
            Request::StoreSnapshot(_) => {
                let ts = self.snapshot_now()?;
                return Ok(Response::StoreSnapshot(m::StoreSnapshotOk { ts }));
            }
            Request::ServerReload(_) => {
                self.reload()?;
                return Ok(Response::ServerReload(m::Empty {}));
            }
            _ => {}
        }
        let req = match self.handle_terminal(req) {
            Ok(done) => {
                self.dirty();
                return done;
            }
            Err(req) => req,
        };
        let mut st = self.state.lock().unwrap();
        let resp = contained(|| self.dispatch(&mut st, conn, req));
        if std::mem::take(&mut st.exit_requested) {
            conn.exit.set(true);
        }
        drop(st);
        self.dirty();
        resp
    }

    /// A pane's terminal and input queue, taken under the state lock and used without it.
    fn terminal(&self, pane: &str) -> R<(SharedTerminal, mpsc::UnboundedSender<Vec<u8>>)> {
        let st = self.state.lock().unwrap();
        let p = st.pane(pane)?;
        Ok((p.vt.clone(), p.input.clone()))
    }

    /// The other panes of `pane`'s tab when that tab broadcasts (ADR-022).
    fn broadcast_targets(
        &self,
        pane: &str,
    ) -> Vec<(String, SharedTerminal, mpsc::UnboundedSender<Vec<u8>>)> {
        let st = self.state.lock().unwrap();
        let Some(tab) = st.panes.get(pane).and_then(|p| st.tabs.get(&p.tab)) else {
            return Vec::new();
        };
        if !tab.broadcast {
            return Vec::new();
        }
        tab.panes()
            .into_iter()
            .filter(|p| p != pane)
            .filter_map(|p| {
                let x = st.panes.get(&p)?;
                Some((p, x.vt.clone(), x.input.clone()))
            })
            .collect()
    }

    /// Records input to a pane (ADR-018 #1).
    fn touch(&self, pane: &str) {
        if let Some(p) = self.state.lock().unwrap().panes.get(pane) {
            p.activity
                .store(crate::bus::now_ms(), std::sync::atomic::Ordering::Relaxed);
        }
    }

    /// Requests that only touch one pane's terminal. `Err` hands the request back.
    fn handle_terminal(&self, req: Request) -> Result<R<Response>, Request> {
        use Request as Q;
        let run = || -> R<Response> {
            Ok(match req.clone() {
                Q::ImageRead(r) => {
                    let (vt, _) = self.terminal(&r.pane_id)?;
                    let vt = vt.lock().unwrap();
                    crate::images::read(&vt, &r, &self.images)?
                }
                Q::ImageList(r) => {
                    let panes: Vec<(String, SharedTerminal)> = {
                        let st = self.state.lock().unwrap();
                        match &r.pane_id {
                            Some(p) => vec![(p.clone(), st.pane(p)?.vt.clone())],
                            None => st
                                .panes
                                .iter()
                                .map(|(id, p)| (id.clone(), p.vt.clone()))
                                .collect(),
                        }
                    };
                    let mut images = Vec::new();
                    for (id, vt) in panes {
                        images.extend(crate::images::list(&id, &vt.lock().unwrap()));
                    }
                    images.sort_by(|a, b| (&a.pane_id, a.image_id).cmp(&(&b.pane_id, b.image_id)));
                    Response::ImageList(m::ImageListOk { images })
                }
                Q::PaneInput(r) => {
                    let (vt, input) = self.terminal(&r.pane_id)?;
                    let out = encode_input(&mut vt.lock().unwrap(), &r.events)?;
                    if !out.is_empty() {
                        let _ = input.send(out);
                    }
                    // A broadcasting tab (ADR-022): keys and pastes reach every other pane of
                    // it too, each encoded for that pane's own modes. Mouse events stay put.
                    let typed: Vec<m::InputEvent> = r
                        .events
                        .iter()
                        .filter(|e| !matches!(e, m::InputEvent::MouseEvent(_)))
                        .cloned()
                        .collect();
                    if !typed.is_empty() {
                        for (id, vt, input) in self.broadcast_targets(&r.pane_id) {
                            let out = encode_input(&mut vt.lock().unwrap(), &typed)?;
                            if !out.is_empty() {
                                let _ = input.send(out);
                            }
                            self.touch(&id);
                        }
                    }
                    self.touch(&r.pane_id);
                    Response::PaneInput(m::Empty {})
                }
                Q::ScrollbackRead(r) => {
                    let (vt, _) = self.terminal(&r.pane_id)?;
                    let mut vt = vt.lock().unwrap();
                    let lines = vt
                        .read_lines(r.from_line, r.count.min(10_000))
                        .map_err(|e| (m::ErrorCode::Internal, e.to_string()))?;
                    Response::ScrollbackRead(m::ScrollbackReadOk {
                        lines: lines.iter().map(|l| crate::frames::cells(l)).collect(),
                        first_line: vt.first_line(),
                    })
                }
                Q::ScrollbackSearch(r) => {
                    let re = regex::Regex::new(&r.regex)
                        .map_err(|e| invalid(format!("bad regex: {e}")))?;
                    let (vt, _) = self.terminal(&r.pane_id)?;
                    let mut vt = vt.lock().unwrap();
                    Response::ScrollbackSearch(m::ScrollbackSearchOk {
                        matches: search(&mut vt, &re, r.from_line, r.dir, r.limit),
                    })
                }
                Q::ScrollbackMarks(r) => {
                    let (vt, _) = self.terminal(&r.pane_id)?;
                    let prompts = vt
                        .lock()
                        .unwrap()
                        .prompt_lines()
                        .map_err(|e| (m::ErrorCode::Internal, e.to_string()))?;
                    Response::ScrollbackMarks(m::ScrollbackMarksOk { prompts })
                }
                Q::ScrollbackClear(r) => {
                    self.terminal(&r.pane_id)?
                        .0
                        .lock()
                        .unwrap()
                        .clear_scrollback();
                    Response::ScrollbackClear(m::Empty {})
                }
                _ => unreachable!(),
            })
        };
        match &req {
            Q::PaneInput(_)
            | Q::ImageRead(_)
            | Q::ImageList(_)
            | Q::ScrollbackRead(_)
            | Q::ScrollbackSearch(_)
            | Q::ScrollbackMarks(_)
            | Q::ScrollbackClear(_) => Ok(run()),
            _ => Err(req),
        }
    }

    fn dispatch(self: &Arc<Self>, st: &mut State, conn: &ConnCtx, req: Request) -> R<Response> {
        use Request as Q;
        Ok(match req {
            Q::Hello(_) => return Err(invalid("already greeted")),
            Q::SessionList(_) => {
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
                Response::SessionList(m::SessionListOk { sessions })
            }
            Q::SessionTabs(r) => {
                let first = st
                    .session(&r.name)?
                    .tabs
                    .first()
                    .cloned()
                    .unwrap_or_default();
                let snapshot = st.snapshot(&r.name, &first)?;
                Response::SessionTabs(m::SessionTabsOk {
                    tabs: snapshot.tabs,
                })
            }
            Q::SessionCreate(r) => {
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
                Response::SessionCreate(m::SessionCreateOk { name: r.name })
            }
            Q::SessionAttach(r) => {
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
                Response::SessionAttach(m::SessionAttachOk { view_id, snapshot })
            }
            Q::SessionDetach(r) => {
                st.view(&r.view_id)?;
                self.detach(st, &r.view_id);
                Response::SessionDetach(m::Empty {})
            }
            Q::SessionRename(r) => {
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
                Response::SessionRename(m::Empty {})
            }
            Q::SessionKill(r) => {
                st.session(&r.name)?;
                self.close_session(st, &r.name);
                Response::SessionKill(m::Empty {})
            }
            Q::ViewResize(r) => {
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
                Response::ViewResize(m::Empty {})
            }
            Q::TabCreate(r) => {
                let (tab_id, pane_id) = self.create_tab(
                    st,
                    &r.session,
                    r.cwd.as_deref(),
                    r.cmd,
                    r.title,
                    r.index,
                    r.restore.unwrap_or(false),
                )?;
                Response::TabCreate(m::TabCreateOk { tab_id, pane_id })
            }
            Q::TabSelect(r) => {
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
                Response::TabSelect(m::Empty {})
            }
            Q::TabClose(r) => {
                st.tab(&r.tab_id)?;
                self.close_tab(st, &r.tab_id);
                Response::TabClose(m::Empty {})
            }
            Q::TabMove(r) => {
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
                Response::TabMove(m::Empty {})
            }
            Q::TabSet(r) => {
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
                        && let Some(first) =
                            tab.tree.as_ref().and_then(|t| t.panes().first().cloned())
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
                Response::TabSet(m::Empty {})
            }
            Q::TabRename(r) => {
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
                Response::TabRename(m::Empty {})
            }
            Q::LayoutSplit(r) => {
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
                    Some(q) => Ratio::new(q.num, q.den)
                        .ok_or_else(|| invalid("ratio must be in [0, 1]"))?,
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
                Response::LayoutSplit(m::LayoutSplitOk { pane_id: new })
            }
            Q::LayoutClose(r) => {
                st.pane(&r.pane_id)?;
                self.remove_pane(st, &r.pane_id);
                Response::LayoutClose(m::Empty {})
            }
            Q::LayoutFocus(r) => {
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
                                m::Direction::H => {
                                    i.checked_sub(1).and_then(|j| order.get(j).cloned())
                                }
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
                Response::LayoutFocus(m::LayoutFocusOk { pane_id: target })
            }
            Q::LayoutResize(r) => {
                let tab_id = st.pane(&r.pane_id)?.tab.clone();
                let tab = st.tabs.get_mut(&tab_id).unwrap();
                let (area, gap) = (tab.area(), tab.gap);
                let moved = tab
                    .tree
                    .as_mut()
                    .is_some_and(|t| t.resize(&r.pane_id, r.dir, r.delta_cells, area, gap));
                if !moved {
                    return Err(invalid("no separator to move in that direction"));
                }
                self.layout_changed(st, &tab_id);
                Response::LayoutResize(m::Empty {})
            }
            Q::LayoutSwap(r) => {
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
                Response::LayoutSwap(m::Empty {})
            }
            Q::LayoutEqualize(r) => {
                let tab = st.tab_mut(&r.tab_id)?;
                if let Some(t) = tab.tree.as_mut() {
                    t.equalize();
                }
                self.layout_changed(st, &r.tab_id);
                Response::LayoutEqualize(m::Empty {})
            }
            Q::LayoutRotate(r) => {
                let tab_id = st.pane(&r.pane_id)?.tab.clone();
                let tab = st.tabs.get_mut(&tab_id).unwrap();
                if !tab.tree.as_mut().is_some_and(|t| t.rotate(&r.pane_id)) {
                    return Err(invalid("pane is not in a split"));
                }
                self.layout_changed(st, &tab_id);
                Response::LayoutRotate(m::Empty {})
            }
            Q::LayoutZoom(r) => {
                let tab = st.tab_mut(&r.tab_id)?;
                tab.zoomed = r.on.unwrap_or(!tab.zoomed);
                let zoomed = tab.zoomed;
                self.layout_changed(st, &r.tab_id);
                Response::LayoutZoom(m::LayoutZoomOk { zoomed })
            }
            Q::LayoutFloat(r) => {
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
                Response::LayoutFloat(m::Empty {})
            }
            Q::LayoutTile(r) => {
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
                Response::LayoutTile(m::Empty {})
            }
            Q::LayoutSetScheme(r) => {
                st.tab_mut(&r.tab_id)?.scheme = r.scheme;
                self.layout_changed(st, &r.tab_id);
                Response::LayoutSetScheme(m::Empty {})
            }
            Q::LayoutGet(r) => {
                let tab = st.tab(&r.tab_id)?;
                Response::LayoutGet(m::LayoutGetOk {
                    tree: tab.tree.as_ref().map(Node::to_proto).unwrap_or_default(),
                    floats: tab.floats_proto(),
                })
            }
            Q::LayoutApply(r) => {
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
                Response::LayoutApply(m::Empty {})
            }
            Q::PaneResize(r) => {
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
                Response::PaneResize(m::Empty {})
            }
            Q::PaneSignal(r) => {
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
                pty::signal_group(group, sig)
                    .map_err(|e| (m::ErrorCode::Internal, e.to_string()))?;
                Response::PaneSignal(m::Empty {})
            }
            Q::PaneInfo(r) => {
                let session = st.session_of_pane(&r.pane_id).unwrap_or_default();
                Response::PaneInfo(st.pane(&r.pane_id)?.info(&session))
            }
            Q::PaneSetMeta(r) => {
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
                Response::PaneSetMeta(m::Empty {})
            }
            Q::PaneMark(r) => {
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
                Response::PaneMark(m::Empty {})
            }
            Q::PaneRespawn(r) => {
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
                Response::PaneRespawn(m::Empty {})
            }
            Q::FrameSubscribe(r) => {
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
                Response::FrameSubscribe(m::Empty {})
            }
            Q::FrameAck(r) => {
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
                Response::FrameAck(m::Empty {})
            }
            Q::ImageRead(_) | Q::ImageList(_) => unreachable!(),
            Q::PaneInput(_)
            | Q::ScrollbackRead(_)
            | Q::ScrollbackSearch(_)
            | Q::ScrollbackMarks(_)
            | Q::ScrollbackClear(_) => {
                unreachable!("handled by handle_terminal")
            }
            Q::EventsSubscribe(_) | Q::EventsUnsubscribe(_) => {
                return Err(invalid("handled by the connection"));
            }
            Q::NotifyPost(r) => {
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
                Response::NotifyPost(m::Empty {})
            }
            Q::PluginPublish(r) => {
                // Relayed unread to every subscriber (ADR-020).
                self.emit(
                    m::PluginData {
                        plugin: r.plugin,
                        data: r.data,
                        ..Default::default()
                    },
                    Scope::default(),
                );
                Response::PluginPublish(m::Empty {})
            }
            Q::ServerInfo(_) => Response::ServerInfo(m::ServerInfoOk {
                version: env!("CARGO_PKG_VERSION").into(),
                uptime: self.started.elapsed().as_millis() as u64,
                sessions: st.sessions.len() as u32,
                panes: st.panes.len() as u32,
                clients: st.conns.len() as u32,
            }),
            Q::ServerDebug(r) => {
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
                Response::ServerDebug(m::ServerDebugOk {
                    level: to_proto_level(femux_log::level()),
                    path: femux_log::current_path()
                        .unwrap_or_else(|| femux_log::path(&self.cfg.name))
                        .display()
                        .to_string(),
                    since: femux_log::level_since(),
                })
            }
            Q::ServerStop(r) => {
                // REQ-LIFE-001: without restore the panes are SIGHUPed; with it they are left to
                // the hangup the kernel sends when the daemon's PTY ends close.
                let restore = self.settings.lock().unwrap().restore.enabled;
                self.exit_kills_panes.store(
                    r.kill_panes || !restore,
                    std::sync::atomic::Ordering::SeqCst,
                );
                st.exit_requested = true;
                Response::ServerStop(m::Empty {})
            }
            Q::ClipboardSet(r) => {
                // The daemon owns no clipboard: attached clients copy the text to their host
                // terminal when they see the event (clipboard plugin, 0.2.0). It remembers
                // the text for panes allowed to read it back (REQ-SEC-002).
                *self.last_clipboard.lock().unwrap() = Some(r.text.clone());
                self.emit(
                    m::ClipboardChanged {
                        text: r.text,
                        source: m::ClipboardSource::Client,
                        pane_id: None,
                        ..Default::default()
                    },
                    Scope::default(),
                );
                Response::ClipboardSet(m::Empty {})
            }
            Q::StoreSnapshot(_) | Q::ServerReload(_) => {
                unreachable!("handled before the state lock")
            }
        })
    }

    pub(crate) fn layout_changed(self: &Arc<Self>, st: &mut State, tab_id: &str) {
        let Some(tab) = st.tabs.get(tab_id) else {
            return;
        };
        let session = tab.session.clone();
        self.emit(tab.layout_event(), State::session_scope(&session));
        self.apply_geometry(st, tab_id);
    }

    /// How many times `pane`'s PTY has been resized (lets tests observe REQ-VIEW-004).
    pub fn pane_resizes(&self, pane: &str) -> Option<u64> {
        self.state
            .lock()
            .unwrap()
            .panes
            .get(pane)
            .map(|p| p.resizes)
    }

    /// SIGHUPs every pane (REQ-LIFE-001 without restore).
    pub fn kill_all(&self) {
        let mut st = self.state.lock().unwrap();
        for pane in st.panes.values_mut() {
            Self::kill_pane(pane);
        }
    }
}

/// Runs a request handler; a panic in it is that request's error, not the daemon's end. The
/// caller holds the state lock outside `f`: unwinding past the guard would poison the lock,
/// and every later request would fail in a daemon that still accepts connections. The panic
/// hook has logged the panic (REQ-LOG-005).
fn contained<T>(f: impl FnOnce() -> R<T>) -> R<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|_| {
        Err((
            m::ErrorCode::Internal,
            "femux hit a bug handling this request; see `femux debug path`".into(),
        ))
    })
}

fn placeholder_fd() -> R<tokio::io::unix::AsyncFd<std::os::fd::OwnedFd>> {
    // Replaced by start_process; a pipe end keeps the type simple until then.
    let (r, _w) = nix::unistd::pipe().map_err(|e| (m::ErrorCode::Internal, e.to_string()))?;
    nix::fcntl::fcntl(
        &r,
        nix::fcntl::FcntlArg::F_SETFL(nix::fcntl::OFlag::O_NONBLOCK),
    )
    .map_err(|e| (m::ErrorCode::Internal, e.to_string()))?;
    tokio::io::unix::AsyncFd::new(r).map_err(|e| (m::ErrorCode::Internal, e.to_string()))
}

fn search(
    vt: &mut Terminal,
    re: &regex::Regex,
    from: i64,
    dir: m::SearchDir,
    limit: u32,
) -> Vec<m::SearchMatch> {
    let (first, last) = (vt.first_line(), vt.size().1 as i64 - 1);
    let lines: Box<dyn Iterator<Item = i64>> = match dir {
        m::SearchDir::Up => Box::new((first..=from.min(last)).rev()),
        m::SearchDir::Down => Box::new(from.max(first)..=last),
    };
    let mut out = Vec::new();
    for line in lines {
        let Ok(rows) = vt.read_lines(line, 1) else {
            break;
        };
        let Some(row) = rows.first() else { continue };
        // Map byte offsets of the line's text back to columns.
        let mut text = String::new();
        let mut col_at = Vec::new();
        for (x, c) in row.iter().enumerate() {
            if c.width == 0 {
                continue;
            }
            let s = if c.text.is_empty() {
                " "
            } else {
                c.text.as_str()
            };
            for _ in 0..s.len() {
                col_at.push(x as u16);
            }
            text.push_str(s);
        }
        col_at.push(row.len() as u16);
        for mat in re.find_iter(&text) {
            let (c0, c1) = (col_at[mat.start()], col_at[mat.end()]);
            out.push(m::SearchMatch {
                line,
                col: c0,
                len: c1 - c0,
            });
            if out.len() >= limit as usize {
                return out;
            }
        }
    }
    out
}

/// What the reader updates as output arrives: the pane's activity and output times
/// (ADR-018 #1, ADR-019 #3) and its byte count (REQ-LOG-006).
struct Clocks {
    activity: Arc<std::sync::atomic::AtomicU64>,
    output: Arc<std::sync::atomic::AtomicU64>,
    bytes_read: Arc<std::sync::atomic::AtomicU64>,
}

async fn reader(
    d: Arc<Daemon>,
    id: String,
    master: Arc<tokio::io::unix::AsyncFd<std::os::fd::OwnedFd>>,
    vt: Arc<Mutex<Terminal>>,
    input: mpsc::UnboundedSender<Vec<u8>>,
    clocks: Clocks,
) {
    let Clocks {
        activity,
        output,
        bytes_read,
    } = clocks;
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let Ok(mut guard) = master.readable().await else {
            return;
        };
        let n = match guard
            .try_io(|fd| nix::unistd::read(fd.get_ref(), &mut buf).map_err(std::io::Error::from))
        {
            Ok(Ok(0)) | Ok(Err(_)) => return,
            Ok(Ok(n)) => n,
            Err(_would_block) => continue,
        };
        let now = crate::bus::now_ms();
        activity.store(now, std::sync::atomic::Ordering::Relaxed);
        output.store(now, std::sync::atomic::Ordering::Relaxed);
        bytes_read.fetch_add(n as u64, std::sync::atomic::Ordering::Relaxed);
        // A clipboard read is answered while the bytes are parsed, so the policy is decided
        // first, from the process in the foreground right now (REQ-SEC-002).
        let read = carries_clipboard_read(&buf[..n]).then(|| d.clipboard_read_source(&*master));
        let (replies, changes) = {
            let mut vt = vt.lock().unwrap();
            if let Some(source) = read {
                vt.set_clipboard_read(source);
            }
            vt.set_passthrough(d.passthrough.load(std::sync::atomic::Ordering::Relaxed));
            vt.write(&buf[..n]);
            let _ = vt.sync();
            (vt.take_pty_output(), vt.take_changes())
        };
        if !replies.is_empty() {
            let _ = input.send(replies);
        }
        if changes != femux_vt::Changes::default() {
            d.pane_changes(&id, changes);
        }
        // The raw bytes, for whoever records the pane (ADR-022).
        if d.bus.lock().unwrap().wants_output(&id) {
            use base64::Engine;
            let scope = d.state.lock().unwrap().pane_scope(&id);
            d.emit(
                m::PaneOutput {
                    pane_id: id.clone(),
                    data: base64::engine::general_purpose::STANDARD.encode(&buf[..n]),
                    ..Default::default()
                },
                scope,
            );
        }
        // Output changes what a snapshot holds only when scrollback is persisted (REQ-STORE-006).
        if d.settings.lock().unwrap().restore.scrollback {
            d.mark_dirty(DIRTY);
        }
        d.dirty();
        // A flooding pane must not monopolize its terminal's lock or a worker thread.
        tokio::task::yield_now().await;
    }
}

async fn writer(
    master: Arc<tokio::io::unix::AsyncFd<std::os::fd::OwnedFd>>,
    mut rx: mpsc::UnboundedReceiver<Vec<u8>>,
) {
    while let Some(bytes) = rx.recv().await {
        let mut off = 0;
        while off < bytes.len() {
            let Ok(mut guard) = master.writable().await else {
                return;
            };
            match guard.try_io(|fd| {
                nix::unistd::write(fd.get_ref(), &bytes[off..]).map_err(std::io::Error::from)
            }) {
                Ok(Ok(n)) => off += n,
                Ok(Err(_)) => return,
                Err(_would_block) => continue,
            }
        }
    }
}

/// Whether `bytes` hold the start of an OSC 52 or OSC 5522 sequence, the two that can ask
/// for the clipboard. A sequence split across reads is decided by the read holding its start.
fn carries_clipboard_read(bytes: &[u8]) -> bool {
    bytes.windows(4).any(|w| w == b"]52;") || bytes.windows(6).any(|w| w == b"]5522;")
}

impl Daemon {
    /// What a clipboard read from the pane on `master` gets: the newest clipboard text when
    /// its foreground command is in `[clipboard] read_allow`, else nothing (REQ-SEC-002).
    /// The command is looked up live and a failed lookup denies: the poller's last answer can
    /// name a program that is no longer in the foreground.
    fn clipboard_read_source(&self, master: &impl std::os::fd::AsFd) -> Option<String> {
        let allow = self.settings.lock().unwrap().read_allow.clone();
        if allow.is_empty() {
            return None;
        }
        let cmd = pty::foreground(master).and_then(pty::proc_name)?;
        if !allow.contains(&cmd) {
            return None;
        }
        Some(
            self.last_clipboard
                .lock()
                .unwrap()
                .clone()
                .unwrap_or_default(),
        )
    }
}

/// Polls the foreground process and cwd (REQ-PTY-002).
async fn poller(
    d: Arc<Daemon>,
    id: String,
    master: Arc<tokio::io::unix::AsyncFd<std::os::fd::OwnedFd>>,
) {
    let mut tick = tokio::time::interval(Duration::from_millis(250));
    loop {
        tick.tick().await;
        let Some(fg) = pty::foreground(master.as_ref()) else {
            continue;
        };
        let cmd = pty::proc_name(fg).unwrap_or_default();
        let cwd = pty::proc_cwd(fg);
        let mut st = d.state.lock().unwrap();
        let scope = st.pane_scope(&id);
        let Some(pane) = st.panes.get_mut(&id) else {
            return;
        };
        let mut changed = false;
        if pane.fg_pid != fg || pane.fg_cmd != cmd {
            pane.fg_pid = fg;
            pane.fg_cmd = cmd.clone();
            // A command ran: the pane is no longer just a restored shell (REQ-STORE-008).
            if fg != pane.pid {
                pane.restored = false;
            }
            d.emit(
                m::PaneFgChanged {
                    pane_id: id.clone(),
                    pid: fg,
                    cmd,
                    ..Default::default()
                },
                scope.clone(),
            );
            changed = true;
        }
        if let Some(cwd) = cwd.filter(|_| pane.osc_cwd.is_none())
            && pane.cwd != cwd
        {
            pane.cwd = cwd.clone();
            d.emit(
                m::PaneCwdChanged {
                    pane_id: id.clone(),
                    cwd,
                    ..Default::default()
                },
                scope,
            );
            changed = true;
        }
        drop(st);
        if changed {
            d.dirty();
        }
    }
}

impl Daemon {
    /// Title, cwd (OSC 7) and bell reports from a pane's terminal (REQ-VT-006).
    fn pane_changes(&self, id: &str, c: femux_vt::Changes) {
        let mut st = self.state.lock().unwrap();
        let scope = st.pane_scope(id);
        let Some(pane) = st.panes.get_mut(id) else {
            return;
        };
        if let Some(title) = c.title {
            pane.title = title.clone();
            self.emit(
                m::PaneTitleChanged {
                    pane_id: id.to_owned(),
                    title,
                    ..Default::default()
                },
                scope.clone(),
            );
        }
        if let Some(url) = c.pwd {
            let cwd = osc7_path(&url);
            pane.osc_cwd = Some(cwd.clone());
            if pane.cwd != cwd {
                pane.cwd = cwd.clone();
                self.emit(
                    m::PaneCwdChanged {
                        pane_id: id.to_owned(),
                        cwd,
                        ..Default::default()
                    },
                    scope.clone(),
                );
            }
        }
        for _ in 0..c.bells {
            self.emit(
                m::PaneBell {
                    pane_id: id.to_owned(),
                    ..Default::default()
                },
                scope.clone(),
            );
        }
        // Progress and private reports, passed on as they are (ADR-019 #1/#2).
        for (state, value) in c.progress {
            self.emit(
                m::PaneProgress {
                    pane_id: id.to_owned(),
                    state,
                    value,
                    ..Default::default()
                },
                scope.clone(),
            );
        }
        for data in c.reports {
            self.emit(
                m::PaneReport {
                    pane_id: id.to_owned(),
                    data,
                    ..Default::default()
                },
                scope.clone(),
            );
        }
        for seq in c.passthrough {
            use base64::Engine;
            self.emit(
                m::PanePassthrough {
                    pane_id: id.to_owned(),
                    data: base64::engine::general_purpose::STANDARD.encode(seq),
                    ..Default::default()
                },
                scope.clone(),
            );
        }
        for text in c.clipboard {
            *self.last_clipboard.lock().unwrap() = Some(text.clone());
            self.emit(
                m::ClipboardChanged {
                    text,
                    source: m::ClipboardSource::Pane,
                    pane_id: Some(id.to_owned()),
                    ..Default::default()
                },
                scope.clone(),
            );
        }
    }
}

/// The protocol's settable levels (ADR-024) as the log's.
pub fn from_proto_level(l: m::LogLevel) -> femux_log::Level {
    match l {
        m::LogLevel::Warn => femux_log::Level::Warn,
        m::LogLevel::Debug => femux_log::Level::Debug,
        m::LogLevel::Trace => femux_log::Level::Trace,
    }
}

/// The log's level as the protocol reports it: below debug mode is `warn`.
pub fn to_proto_level(l: Option<femux_log::Level>) -> m::LogLevel {
    match l {
        Some(femux_log::Level::Trace) => m::LogLevel::Trace,
        Some(femux_log::Level::Debug) => m::LogLevel::Debug,
        _ => m::LogLevel::Warn,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_panicking_request_fails_alone_and_leaves_the_lock_usable() {
        let state = Mutex::new(1);
        let r: R<()> = {
            let mut st = state.lock().unwrap();
            contained(|| {
                *st += 1;
                panic!("bug");
            })
        };
        assert_eq!(r.unwrap_err().0, m::ErrorCode::Internal);
        assert_eq!(*state.lock().unwrap(), 2, "not poisoned");
        assert_eq!(contained(|| Ok(3)).unwrap(), 3);
    }

    #[test]
    fn osc7_urls_become_paths() {
        assert_eq!(osc7_path("file://host/tmp/x"), "/tmp/x");
        assert_eq!(osc7_path("file:///tmp"), "/tmp");
        assert_eq!(osc7_path("/plain"), "/plain");
    }
}

/// Options for [`Daemon::spawn_pane_with`].
#[derive(Debug, Default)]
pub(crate) struct SpawnOpts {
    /// Reuse this id (restore keeps ids stable, REQ-PTY-005).
    pub id: Option<PaneId>,
    pub restore: bool,
    pub restored: bool,
    pub extra_env: Vec<(String, String)>,
    pub meta: BTreeMap<String, String>,
    /// Bytes replayed into the terminal before the process starts (REQ-STORE-006).
    pub history: Option<Vec<u8>>,
    /// Start the process this much later (REQ-STORE-005).
    pub delay: Option<Duration>,
}
