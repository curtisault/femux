//! REQ-UI-050: what the client leaves on a real terminal. The client runs in a pane of another
//! femux, whose terminal engine then holds exactly what the host terminal would show.

mod common;

use std::time::{Duration, Instant};

use common::{Env, FEMUX, wait_until};

/// Characters terminals disagree on: `⤴️`, `⏱️`, `☁️` and `1️⃣` are one cell or two and the joined
/// ones two or four, depending on the terminal and its mode 2027; `☰` became wide in Unicode 16.
/// Each line ends at the last column, where a cell too many wraps.
const LINES: &[&str] = &[
    "\u{2934}\u{fe0f} #31  \u{25eb} 9.8%/1M \u{27f2}  $0.72",
    "\u{23f1}\u{fe0f} 51s on \u{2601}\u{fe0f}  (us-east-1) took 2m46s",
    "\u{1f469}\u{200d}\u{1f4bb} joined \u{1f1fa}\u{1f1f8} flag \u{1f44d}\u{1f3fd} skin",
    "1\u{fe0f}\u{20e3} key \u{2630} menu \u{4e2d}\u{6587} cjk \u{1f980} crab",
];

/// A pane's rows without what may differ by design: emoji style, blanks beside a glyph, and
/// what a joined emoji is made of after its first part.
fn rows(env: &Env, pane: &str) -> Vec<String> {
    env.run(&["pane", "cat", "--pane", pane])
        .lines()
        .map(|l| {
            l.replace(
                [
                    '\u{fe0f}',
                    ' ',
                    '\u{200d}',
                    '\u{1f4bb}',
                    '\u{1f1f8}',
                    '\u{1f3fd}',
                ],
                "",
            )
        })
        .filter(|l| !l.is_empty())
        .collect()
}

/// Waits until the host shows `pane` of the guest and nothing else, below the guest's bar.
fn shows(host: &Env, guest: &Env, pane: &str, how: &str) {
    let end = Instant::now() + Duration::from_secs(8);
    loop {
        let want = rows(guest, pane);
        let mut got = rows(host, "h:1.1");
        got.pop();
        if got == want {
            return;
        }
        assert!(
            Instant::now() < end,
            "{how}, {pane}: the terminal shows\n{}\nbut the pane holds\n{}",
            got.join("\n"),
            want.join("\n")
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn check(host_mode: char, program_mode: char) {
    let how = format!("host 2027{host_mode}, program 2027{program_mode}");
    let (host, guest) = (Env::new(), Env::new());
    guest.write_config("[bar]\nmodules = []\n");
    guest.run(&["daemon"]);
    guest.run(&["new", "s"]);
    host.run(&["daemon"]);
    host.run(&["new", "h"]);
    let file = guest.dir.path().join("lines");
    let text: String = LINES
        .iter()
        .map(|l| format!("{l}\x1b[76G|end|\r\n"))
        .collect();
    std::fs::write(
        &file,
        format!("\x1b[H\x1b[2J\x1b[?2027{program_mode}{text}"),
    )
    .unwrap();
    let home = guest.dir.path().display();
    let attach = format!(
        "printf '\\033[?2027{host_mode}'; clear; env -u FEMUX_PANE -u FEMUX_SOCKET HOME={home} \
         XDG_CONFIG_HOME={home}/config XDG_STATE_HOME={home}/state \
         FEMUX_CONFIG={home}/config/femux/config.toml {FEMUX} --socket {} attach s",
        guest.socket().display()
    );
    host.run(&["pane", "send", "-p", "h:1.1", &attach]);
    guest.run(&[
        "pane",
        "wait",
        "-p",
        "s:1.1",
        "--for",
        r"\$",
        "--timeout",
        "10",
    ]);
    let cat = format!("cat {}", file.display());
    guest.run(&["pane", "send", "-p", "s:1.1", &cat]);
    guest.run(&[
        "pane",
        "wait",
        "-p",
        "s:1.1",
        "--for",
        "crab",
        "--timeout",
        "10",
    ]);
    shows(&host, &guest, "s:1.1", &how);
    // Another tab: nothing of the first may stay.
    host.run(&[
        "pane",
        "send",
        "-p",
        "h:1.1",
        "--key",
        "ctrl+space",
        "--key",
        "t",
    ]);
    // The key goes through the host's pane and the client before there is a second tab.
    wait_until("the second tab", Duration::from_secs(10), || {
        guest.try_run(&["pane", "cat", "--pane", "s:2.1"]).0
    });
    guest.run(&[
        "pane",
        "wait",
        "-p",
        "s:2.1",
        "--for",
        r"\$",
        "--timeout",
        "10",
    ]);
    shows(&host, &guest, "s:2.1", &how);
    host.run(&[
        "pane",
        "send",
        "-p",
        "h:1.1",
        "--key",
        "ctrl+space",
        "--key",
        "1",
    ]);
    shows(&host, &guest, "s:1.1", &how);
}

#[test]
fn ui_050_no_character_leaves_others_behind() {
    // Every pairing of a terminal and a program that do or do not join characters.
    std::thread::scope(|s| {
        for host in ['l', 'h'] {
            for program in ['l', 'h'] {
                s.spawn(move || check(host, program));
            }
        }
    });
}
