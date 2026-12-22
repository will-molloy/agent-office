//! Draws the whole frame, with every piece of text fitted to its place so
//! drawing never clips, and records where clickable things landed.
//!
//! The frame's border carries the app title, the header counts and the key
//! hints. Inside, the office takes the top half, and the table takes the
//! rest. The office is six pictures, or six room boxes that show their agents
//! as sprites when there are no pictures to draw. A pane can sit on top, and
//! since pictures sit above text, the office shows as boxes under it.

use std::time::Duration;

use chrono::{DateTime, Utc};
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Block, Clear, Widget};

use crate::domain::presence::Group;
use crate::text;
use crate::ui::ascii_office::{self, sprites};
use crate::ui::input::Hits;
use crate::ui::pixel_office::{self, Pictures};
use crate::ui::rows::Row;
use crate::ui::state::Ui;
use crate::ui::theme::{Palette, Tone};
use crate::ui::{panes, table};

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
    let (footer, tone) = match ui.hint {
        Some(hint) => (format!(" {} ", hint.text()), Tone::Attention),
        None if area.width >= 100 => {
            let sort = ui.sort.name();
            let keys = format!("↑↓←→ select · enter open · s sort: {sort} · r rescan");
            (format!(" q quit · {keys} · ? help "), Tone::Plain)
        }
        None => (" q quit · ? help ".to_owned(), Tone::Plain),
    };
    let footer = text::fit(&footer, border);
    let style = ui.palette.style(tone);
    buf.set_string(area.x + 1, area.bottom() - 1, footer, style);

    let inner = Block::bordered().inner(area);
    let office = inner.width >= MIN_OFFICE_W && inner.height >= MIN_OFFICE_H;
    let top = match office {
        true => ascii_office::height(inner.height / 2),
        false => 1,
    };
    let [top_area, table_area] =
        Layout::vertical([Constraint::Length(top), Constraint::Fill(1)]).areas(inner);
    let protocol = pictures.as_ref().map(|p| p.protocol());
    let drawn = match pictures {
        Some(pictures) if office && ui.pane.is_none() => {
            let mut floor = Hits::default();
            let drawn = pixel_office::draw(rows, ui, pictures, clock, top_area, buf, &mut floor);
            match drawn {
                true => hits.targets.extend(floor.targets),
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
        let beat = sprites::beat(now);
        ascii_office::draw(rows, ui, beat, top_area, buf, &mut hits);
    } else if !office {
        let note = text::fit(TOO_SMALL, usize::from(top_area.width));
        let x = top_area.x + (top_area.width - text::width(&note) as u16) / 2;
        let style = ui.palette.style(Tone::Secondary);
        buf.set_string(x, top_area.y, note, style);
    }
    table::draw(rows, ui, table_area, buf, &mut hits);
    if let Some(pane) = ui.pane {
        panes::draw(pane, rows, ui, protocol, buf);
    }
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
    use super::*;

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
