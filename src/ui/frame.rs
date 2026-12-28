//! Draws the whole frame, with every piece of text fitted to its place so
//! drawing never clips, and records where clickable things landed.
//!
//! The frame's border carries the app title, the header counts and the key
//! hints. Inside, the office takes the top half, or the height the person
//! dragged its divider to, and the table takes the rest. The office is six
//! pictures, or six room boxes that show their agents as sprites when there
//! are no pictures to draw. Nothing is drawn over the office, so it keeps its
//! pictures at every size where it fits.

use std::time::Duration;

use chrono::{DateTime, Utc};
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Block, Clear, Widget};

use crate::domain::presence::Group;
use crate::text;
use crate::ui::ascii_office::{self, sprites};
use crate::ui::divider::{Divider, MIN_OFFICE};
use crate::ui::input::Hits;
use crate::ui::pixel_office::{self, Pictures};
use crate::ui::rows::Row;
use crate::ui::state::{Focus, Ui};
use crate::ui::table;
use crate::ui::theme::{Palette, Tone};

/// Shown in place of the office when the terminal is too small for it.
pub const TOO_SMALL: &str = "Terminal too small for the office";

const APP_TITLE: &str = " Agent Office ";

/// Smallest inner area that fits the office above the table.
const MIN_OFFICE_W: u16 = 60;
const MIN_OFFICE_H: u16 = 20;

/// One line of text in pieces, each with its tone.
pub type Spans = Vec<(String, Tone)>;

/// Draws `rows`, in table order, as `ui` sees them at `now`, filling `buf`,
/// with the office as `pictures` at `clock` when the terminal draws them.
pub fn draw(
    rows: &[Row],
    ui: &Ui,
    now: DateTime<Utc>,
    mut pictures: Option<&mut Pictures>,
    clock: Duration,
    buf: &mut Buffer,
) -> Hits {
    let mut hits = Hits::default();
    let area = buf.area;
    if area.height < 2 {
        return hits;
    }
    let border = usize::from(area.width.saturating_sub(2));
    Block::bordered().render(area, buf);
    if let Some(pictures) = pictures.as_deref_mut() {
        pictures.begin_frame(area);
    }
    let counts = counts(rows);
    let counts = if text::width(APP_TITLE) + 1 + width(&counts) <= border {
        let bold = Style::new().add_modifier(Modifier::BOLD);
        buf.set_string(area.x + 1, area.y, APP_TITLE, bold);
        counts
    } else {
        fit_spans(counts, border)
    };
    let x = area.right().saturating_sub(1 + width(&counts) as u16);
    put_spans(buf, (x, area.y), counts, ui.palette);
    let inner = Block::bordered().inner(area);
    let office = inner.width >= MIN_OFFICE_W && inner.height >= MIN_OFFICE_H;
    let least = match pictures.as_deref() {
        Some(pictures) => pictures.least_office_rows(inner.width),
        None => MIN_OFFICE,
    };
    let top = match office {
        true => ui.split.office_rows(inner.height, least),
        false => 1,
    };
    if office {
        hits.divider = Some(Divider::new(inner, top, least));
    }
    let [top_area, table_area] =
        Layout::vertical([Constraint::Length(top), Constraint::Fill(1)]).areas(inner);
    let drawn = match pictures {
        Some(pictures) if office => {
            let mut floor = Hits::default();
            let drawn = pixel_office::draw(rows, ui, pictures, clock, top_area, buf, &mut floor);
            match drawn {
                true => {
                    hits.targets.extend(floor.targets);
                    (hits.pictures, hits.selected) = (floor.pictures, floor.selected);
                    hits.rooms_focused = ui.focus == Focus::Rooms;
                }
                false => Clear.render(top_area, buf),
            }
            drawn
        }
        Some(pictures) => {
            pictures.hide();
            false
        }
        None => false,
    };
    if office && !drawn {
        let step = sprites::step(now);
        ascii_office::draw(rows, ui, step, top_area, buf, &mut hits);
    } else if !office {
        let note = text::fit(TOO_SMALL, usize::from(top_area.width));
        let x = top_area.x + (top_area.width - text::width(&note) as u16) / 2;
        let style = ui.palette.style(Tone::Secondary);
        buf.set_string(x, top_area.y, note, style);
    }
    table::draw(rows, ui, table_area, buf, &mut hits);

    let (footer, tone) = match ui.hint {
        Some(hint) => (format!(" {} ", hint.text()), Tone::Attention),
        None if area.width < 100 => (" q quit ".to_owned(), Tone::Plain),
        None if hits.rooms_focused => {
            let keys = "↑↓←→ or middle-drag pan · +/- or wheel zoom · tab back to table";
            (format!(" q quit · {keys} "), Tone::Plain)
        }
        None => {
            let sort = ui.sort.name();
            let keys = format!("↑↓←→ select · enter open · s sort: {sort} · r rescan");
            let more = match (area.width >= 130, hits.pictures.is_empty()) {
                (false, _) => "",
                (true, false) => " · +/- or wheel zoom · tab pan rooms · drag edge resize",
                (true, true) => " · drag edge resize",
            };
            (format!(" q quit · {keys}{more} "), Tone::Plain)
        }
    };
    let footer = text::fit(&footer, border);
    let style = ui.palette.style(tone);
    buf.set_string(area.x + 1, area.bottom() - 1, footer, style);
    hits
}

/// Such as ` 3 working · 2 idle · 4 home `, leaving out zeros, so the counts
/// add up to the number of agents.
fn counts(rows: &[Row]) -> Spans {
    let groups = [
        (Group::NeedAttention, "need attention", Tone::Attention),
        (Group::Working, "working", Tone::Plain),
        (Group::Idle, "idle", Tone::Plain),
        (Group::Home, "home", Tone::Secondary),
    ];
    let mut spans = vec![(" ".to_owned(), Tone::Plain)];
    for (group, name, tone) in groups {
        let count = rows.iter().filter(|r| r.presence.group() == group).count();
        if count > 0 {
            if spans.len() > 1 {
                spans.push((" · ".into(), Tone::Plain));
            }
            spans.push((format!("{count} {name}"), tone));
        }
    }
    if spans.len() == 1 {
        spans.push(("no agents".into(), Tone::Plain));
    }
    spans.push((" ".into(), Tone::Plain));
    spans
}

fn width(spans: &Spans) -> usize {
    spans.iter().map(|(text, _)| text::width(text)).sum()
}

/// Keeps the spans that fit in `width` columns and fits the first that
/// doesn't. When no room is left for it, the last kept span ends in `…`.
pub fn fit_spans(spans: Spans, width: usize) -> Spans {
    let mut left = width;
    let mut fitted: Spans = Vec::new();
    for (text, tone) in spans {
        let span_width = text::width(&text);
        if span_width > left {
            let cut = match (left, fitted.pop()) {
                (0, Some((kept, kept_tone))) => {
                    let kept_width = text::width(&kept);
                    (text::fit(&(kept + text.as_str()), kept_width), kept_tone)
                }
                (_, kept) => {
                    fitted.extend(kept);
                    (text::fit(&text, left), tone)
                }
            };
            fitted.push(cut);
            break;
        }
        left -= span_width;
        fitted.push((text, tone));
    }
    fitted
}

/// Draws `spans` left to right from `(x, y)`.
pub fn put_spans(buf: &mut Buffer, (mut x, y): (u16, u16), spans: Spans, palette: Palette) {
    for (text, tone) in spans {
        buf.set_string(x, y, &text, palette.style(tone));
        x += text::width(&text) as u16;
    }
}

#[cfg(test)]
mod tests {
    use ratatui::layout::Rect;

    use super::*;
    use crate::ui::divider::Split;

    #[test]
    fn draw_gives_the_office_the_height_the_split_asks_for() {
        let table_at = |split| {
            let ui = Ui {
                split,
                ..Ui::default()
            };
            let mut buf = Buffer::empty(Rect::new(0, 0, 70, 40));
            let now = chrono::DateTime::UNIX_EPOCH;
            let hits = draw(&[], &ui, now, None, Duration::ZERO, &mut buf);
            (hits.table, hits.divider)
        };

        let (even, divider) = table_at(Split::Even);
        let (tall, _) = table_at(Split::Office(25));
        let (short, _) = table_at(Split::Office(1));

        assert_eq!(even, Rect::new(1, 20, 68, 19));
        assert_eq!(tall, Rect::new(1, 26, 68, 13));
        assert_eq!(short, Rect::new(1, 12, 68, 27));
        assert_eq!(divider, Some(Divider::new(Rect::new(1, 1, 68, 38), 19, 11)));
    }

    #[test]
    fn fit_spans_cuts_the_first_span_that_overflows() {
        let spans = |texts: &[&str]| texts.iter().map(|t| (t.to_string(), Tone::Plain)).collect();
        let counts: Spans = spans(&[" ", "3 working", " · ", "2 idle", " "]);

        assert_eq!(
            fit_spans(counts.clone(), 12),
            spans(&[" ", "3 working", "…"])
        );
        assert_eq!(fit_spans(counts, 10), spans(&[" ", "3 workin…"]));
    }
}
