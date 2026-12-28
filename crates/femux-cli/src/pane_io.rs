//! `femux pane send` and `femux pane wait` (REQ-CLI-005).

use std::time::{Duration, Instant};

use femux_client::keys::Chord;
use femux_plugin::CliCore;
use femux_proto::Event;
use femux_proto::msg as m;
use serde_json::json;

use crate::conn::Conn;
use crate::{R, err, ok};

pub enum Until<'a> {
    Text(&'a str),
    Quiet(Duration),
    Exit,
}

/// The keys with a name (`spec/protocol` `KeyEvent.key`); any other name is a typing mistake.
fn known(key: &str) -> bool {
    const NAMES: &[&str] = &[
        "enter",
        "tab",
        "backspace",
        "escape",
        "space",
        "up",
        "down",
        "left",
        "right",
        "home",
        "end",
        "pageup",
        "pagedown",
        "insert",
        "delete",
    ];
    let function = key.strip_prefix('f').and_then(|n| n.parse::<u8>().ok());
    key.chars().count() == 1 || NAMES.contains(&key) || matches!(function, Some(1..=24))
}

pub fn send(c: &mut Conn, pane: &str, text: &str, keys: &[String], no_enter: bool) -> R {
    // Every key is checked before anything is typed.
    let mut presses = Vec::new();
    for k in keys {
        let chord = Chord::parse(k)
            .filter(|c| known(&c.key))
            .ok_or_else(|| format!("{k:?} is not a key; examples: ctrl+c, escape, enter, up"))?;
        presses.push(m::InputEvent::KeyEvent(chord.event()));
    }
    if !text.is_empty() {
        let enter = keys.is_empty() && !no_enter;
        c.request(femux_plugin::type_into(pane, text, enter))
            .or_else(err)?;
    }
    if !presses.is_empty() {
        c.call(m::PaneInput {
            pane_id: pane.to_owned(),
            events: presses,
        })
        .or_else(err)?;
    }
    ok("", json!({"pane_id": pane, "text": text, "keys": keys}))
}

/// The oldest line of the pane's history: it moves down as output scrolls off the screen.
fn oldest(c: &mut Conn, pane: &str) -> Result<i64, String> {
    c.call(m::ScrollbackRead {
        pane_id: pane.to_owned(),
        from_line: 0,
        count: 1,
    })
    .map(|r| r.first_line)
    .or_else(err)
}

/// The text of a line that matches, at or below `from`.
fn matching(c: &mut Conn, pane: &str, regex: &str, from: i64) -> Result<Option<String>, String> {
    let found = c
        .call(m::ScrollbackSearch {
            pane_id: pane.to_owned(),
            regex: regex.to_owned(),
            from_line: from,
            dir: m::SearchDir::Down,
            limit: 1,
        })
        .or_else(err)?;
    let Some(hit) = found.matches.first() else {
        return Ok(None);
    };
    let read = c
        .call(m::ScrollbackRead {
            pane_id: pane.to_owned(),
            from_line: hit.line,
            count: 1,
        })
        .or_else(err)?;
    let text = read.lines.first().map(|l| {
        l.iter()
            .map(|c| if c.ch.is_empty() { " " } else { c.ch.as_str() })
            .collect::<String>()
    });
    Ok(Some(text.unwrap_or_default().trim_end().to_owned()))
}

pub fn wait(c: &mut Conn, pane: &str, until: Until, timeout: Option<Duration>) -> R {
    let deadline = timeout.map(|t| Instant::now() + t);
    // Subscribed before the first look, so nothing falls in between.
    let mut kinds = vec!["pane.exited".to_owned()];
    if !matches!(until, Until::Exit) {
        kinds.push("pane.output".into());
    }
    c.call(m::EventsSubscribe {
        kinds: Some(kinds),
        pane: Some(pane.to_owned()),
        ..Default::default()
    })
    .or_else(err)?;
    let info = c
        .call(m::PaneInfo {
            pane_id: pane.to_owned(),
        })
        .or_else(err)?;
    let ended = |code: i32| match until {
        Until::Exit => ok(code.to_string(), json!({"pane_id": pane, "exit": code})),
        _ => Err(format!("the pane's process ended with {code}")),
    };
    let start = match until {
        Until::Text(_) => oldest(c, pane)?,
        _ => 0,
    };
    let mut look = true;
    let mut last = Instant::now();
    loop {
        if let Until::Text(re) = until
            && look
        {
            let scrolled = oldest(c, pane)? - start;
            if let Some(line) = matching(c, pane, re, scrolled.min(0))? {
                return ok(line.clone(), json!({"pane_id": pane, "line": line}));
            }
            look = false;
        }
        if let Some(code) = info.exit {
            return ended(code);
        }
        let now = Instant::now();
        let quiet_at = match until {
            Until::Quiet(d) => Some(last + d),
            _ => None,
        };
        if quiet_at.is_some_and(|q| q <= now) {
            return ok("", json!({"pane_id": pane, "quiet": true}));
        }
        if deadline.is_some_and(|d| d <= now) {
            return Err("timed out".into());
        }
        let wake = [quiet_at, deadline].into_iter().flatten().min();
        match c.next_event(wake.map(|w| w - now)) {
            Some(Event::PaneOutput(e)) if e.pane_id == pane => {
                last = Instant::now();
                look = true;
                // One look for a burst of output, not one per chunk.
                if matches!(until, Until::Text(_)) {
                    std::thread::sleep(Duration::from_millis(20));
                }
            }
            Some(Event::PaneExited(e)) if e.pane_id == pane => return ended(e.code),
            Some(_) => {}
            None if wake.is_some_and(|w| w <= Instant::now()) => {}
            None => return Err("the daemon went away".into()),
        }
    }
}
