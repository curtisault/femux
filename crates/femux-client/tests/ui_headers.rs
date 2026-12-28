//! REQ-UI-013: pane headers and state borders; REQ-UI-020: what agents need, on the tab strip.

mod common;

use common::Drive;
use femux_client::config::ClientConfig;
use femux_client::theme::Theme;
use femux_proto::msg as m;
use termwiz::color::ColorAttribute;

async fn set(d: &mut Drive, pane: &str, kv: &[(&str, &str)]) {
    let set = kv.iter().map(|(k, v)| ((*k).into(), (*v).into())).collect();
    d.obs
        .call(m::PaneSetMeta {
            pane_id: pane.into(),
            set: Some(set),
            unset: None,
        })
        .await
        .unwrap();
}

/// The foreground color at a cell.
fn color(d: &mut Drive, x: usize, y: usize) -> ColorAttribute {
    let (w, h) = (d.app.cols as usize, d.app.rows as usize);
    let mut s = termwiz::surface::Surface::new(w, h);
    femux_client::render::render(&mut d.app, &Theme::dark(), &mut s);
    s.screen_cells()[y][x].attrs().foreground()
}

#[tokio::test(flavor = "multi_thread")]
async fn ui_013_split_panes_say_which_agent_they_hold_and_its_state() {
    let mut d = Drive::with(ClientConfig::default(), vec![], 120, 30).await;
    d.h.daemon().settings.lock().top_row = true;
    // Tabs opened from now on keep the row.
    d.obs
        .call(m::TabCreate {
            session: "s".into(),
            cwd: None,
            cmd: None,
            title: None,
            index: None,
            restore: None,
        })
        .await
        .unwrap();
    d.press_all(&["ctrl+space", "2"]).await;
    d.until("tab 2", |a| a.model.current == a.model.tabs[1].id)
        .await;
    let left = d.app.model.focused_id().unwrap();
    // A lone pane uses the whole tab, without a header.
    d.until("lone pane", |a| {
        a.model
            .focused()
            .and_then(|p| p.screen.as_ref())
            .is_some_and(|s| (s.rect.y, s.rect.h) == (0, 29))
    })
    .await;
    d.press_all(&["ctrl+space", "|"]).await;
    d.until("split", |a| {
        a.model.focused_id().is_some_and(|f| f != left)
            && a.model
                .focused()
                .and_then(|p| p.screen.as_ref())
                .is_some_and(|s| (s.rect.y, s.rect.h) == (1, 28))
    })
    .await;
    let since = (femux_client::nav::now_ms() - 65_000).to_string();
    set(
        &mut d,
        &left,
        &[
            ("agent.state", "blocked"),
            ("agent.name", "codex"),
            ("agent.source", "hook"),
            ("agent.since", &since),
        ],
    )
    .await;
    d.settle().await;
    let screen = d.screen();
    let top = screen.lines().next().unwrap().to_owned();
    let (l, r) = top
        .split_once('┬')
        .expect("the border hangs from the header row");
    assert!(l.starts_with("─ codex ") && l.contains(".tmp"), "{top}");
    assert!(
        l.contains("■ blocked 1m0") && l.ends_with("hook ─"),
        "{top}"
    );
    assert!(!r.contains("blocked") && r.starts_with("─ "), "{top}");
    // Focus is the right pane: its header is accented, the blocked one warns.
    let t = Theme::dark();
    let bar = l.chars().count();
    assert_eq!(color(&mut d, 0, 0), t.warn);
    assert_eq!(color(&mut d, bar + 1, 0), t.accent);
    // The tab strip says so too, and still does after a visit.
    let strip = screen.lines().last().unwrap().to_owned();
    assert!(strip.contains('■'), "{strip}");
    d.press_all(&["ctrl+space", "1"]).await;
    d.press_all(&["ctrl+space", "2"]).await;
    assert!(d.app.model.tab_needs(&d.app.model.tabs[1]).is_some());
    // With the panel focused no pane looks focused, and none shows a cursor.
    d.press_all(&["ctrl+space", "ctrl+b"]).await;
    let x = d.app.layout().panes.x as usize;
    let w = d.app.cols as usize;
    for at in x..w {
        assert_ne!(color(&mut d, at, 0), t.accent, "{at}");
    }
}
