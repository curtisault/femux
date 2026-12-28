//! Characters whose width is in dispute (REQ-UI-050). The pane's terminal engine, termwiz and
//! the host terminal each have their own table, and disagree on emoji with a variation
//! selector, joined emoji and what newer Unicode versions changed. The engine's width decides
//! where cells are; the host is never trusted to have advanced as far.

use termwiz::cell::grapheme_column_width;
use termwiz::surface::{Change, Position, Surface};

/// Fills the second cell of a character that is wide in the pane but narrow for termwiz.
/// [`settle`] never writes it: the host has the character's other half there.
const PAD: char = '\u{10FFFD}';

/// A character every terminal gives the same width.
fn plain_char(c: char) -> bool {
    matches!(c, ' '..='~' | '\u{a1}'..='\u{ac}' | '\u{ae}'..='\u{2ff}' | '\u{370}'..='\u{482}'
        | '\u{2010}'..='\u{2027}' | '\u{2190}'..='\u{2319}' | '\u{2400}'..='\u{25fc}'
        | '\u{2800}'..='\u{28ff}' | '\u{3041}'..='\u{3096}' | '\u{30a1}'..='\u{30fa}'
        | '\u{4e00}'..='\u{9fff}' | '\u{ac00}'..='\u{d7a3}')
}

/// Whether a cell's text can be written in one run with its neighbours.
pub fn plain(cell: &str) -> bool {
    let mut c = cell.chars();
    matches!((c.next(), c.next()), (Some(c), None) if plain_char(c))
}

/// A cell's text as termwiz has to be given it to take `width` cells.
pub fn fit(cell: &str, width: usize) -> String {
    let same = |s: &str| grapheme_column_width(s, None) == width;
    if same(cell) {
        return cell.to_owned();
    }
    if width == 1 {
        // An emoji the pane keeps to one cell: its text form is one cell everywhere.
        let text = cell.replace('\u{fe0f}', "");
        if same(&text) {
            return text;
        }
    } else if grapheme_column_width(cell, None) == 1 {
        return format!("{cell}{PAD}");
    }
    " ".repeat(width)
}

/// Rewrites a diff so that the host's own widths cannot shift anything: after each disputed
/// character the cursor is put where the next cell is, and the cells it covers are blanked
/// first, so nothing old shows beside it on a host that draws it narrower.
pub fn settle(changes: Vec<Change>, next: &Surface) -> Vec<Change> {
    if changes
        .iter()
        .all(|c| !matches!(c, Change::Text(t) if !t.chars().all(plain_char)))
    {
        return changes;
    }
    let lines = next.screen_lines();
    let at = |x, y| Change::CursorPosition {
        x: Position::Absolute(x),
        y: Position::Absolute(y),
    };
    let mut out = Vec::with_capacity(changes.len() * 2);
    let (mut x, mut y) = (0, 0);
    for change in changes {
        let text = match change {
            Change::CursorPosition {
                x: Position::Absolute(cx),
                y: Position::Absolute(cy),
            } => {
                (x, y) = (cx, cy);
                out.push(change);
                continue;
            }
            Change::Text(t) => t,
            other => {
                out.push(other);
                continue;
            }
        };
        // The text is these cells of the line, whatever the characters would join up to.
        let mut rest = text.as_str();
        let mut run = String::new();
        let cells = lines.get(y).into_iter().flat_map(|l| l.visible_cells());
        let start = x;
        for cell in cells.skip_while(|c| c.cell_index() < start) {
            let Some(r) = rest.strip_prefix(cell.str()).filter(|_| !rest.is_empty()) else {
                break;
            };
            rest = r;
            x += cell.width();
            if plain(cell.str()) {
                run.push_str(cell.str());
                continue;
            }
            if !run.is_empty() {
                out.push(Change::Text(std::mem::take(&mut run)));
            }
            if !cell.str().starts_with(PAD) {
                let from = x - cell.width();
                if cell.width() == 2 {
                    out.push(Change::Text("  ".into()));
                    out.push(at(from, y));
                }
                out.push(Change::Text(cell.str().to_owned()));
            }
            out.push(at(x, y));
        }
        run.push_str(rest);
        if !run.is_empty() {
            out.push(Change::Text(run));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_050_cells_take_the_width_the_pane_gives_them() {
        for (cell, width, want) in [
            ("a", 1, "a"),
            ("中", 2, "中"),
            ("☁\u{fe0f}", 2, "☁\u{fe0f}"),
            ("☁\u{fe0f}", 1, "☁"),
            ("🇺🇸", 2, "🇺🇸"),
            ("☰", 2, "☰\u{10FFFD}"),
            ("\u{ad}", 1, " "),
        ] {
            let got = fit(cell, width);
            assert_eq!(got, want);
            assert_eq!(termwiz::cell::unicode_column_width(&got, None), width);
        }
    }

    #[test]
    fn ui_050_plain_text_is_written_as_it_was() {
        let changes = vec![Change::Text("│ ls ─ é 中文".into())];
        assert_eq!(settle(changes.clone(), &Surface::new(20, 1)), changes);
    }
}
