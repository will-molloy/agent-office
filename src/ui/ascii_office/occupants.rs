//! The agents inside one room box, drawn as sprite cards when they all fit,
//! else one line each.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

use crate::domain::room::Room;
use crate::text;
use crate::ui::ascii_office::sprites::{self, Animation};
use crate::ui::input::Hits;
use crate::ui::rows::Row;
use crate::ui::state::{Target, Ui};
use crate::ui::theme::Tone;

/// Lines of a card, which is a sprite with the agent's name under it.
const CARD_ROWS: u16 = sprites::ROWS as u16 + 1;

/// Narrowest and widest card, in columns, including a one-column gap.
const MIN_CARD_W: usize = 14;
const MAX_CARD_W: usize = 24;

/// Columns a face and the space after it take on a one-line agent.
const FACE_W: usize = 5;

const BOLD: Style = Style::new().add_modifier(Modifier::BOLD);

/// The agents inside one room, drawn at `step`.
pub struct Occupants<'a> {
    pub inside: Vec<&'a Row<'a>>,
    pub room: Room,
    pub step: usize,
}

impl Occupants<'_> {
    /// Draws whole sprites when every agent fits as a card. Otherwise draws
    /// one line per agent, and when those don't fit, the last line says how
    /// many more there are. Everything keeps one column clear of each border.
    pub fn draw(&self, ui: &Ui, inner: Rect, buf: &mut Buffer, hits: &mut Hits) {
        let area = Rect {
            x: inner.x + 1,
            width: inner.width.saturating_sub(1),
            ..inner
        };
        match cards_per_row(self.inside.len(), area) {
            Some(per_row) => self.cards(per_row, ui, area, buf, hits),
            None => self.lines(ui, area, buf, hits),
        }
    }

    fn cards(&self, per_row: usize, ui: &Ui, area: Rect, buf: &mut Buffer, hits: &mut Hits) {
        let card_w = (usize::from(area.width) / per_row).min(MAX_CARD_W);
        for (i, row) in self.inside.iter().enumerate() {
            let x = area.x + ((i % per_row) * card_w) as u16;
            let y = area.y + (i / per_row) as u16 * CARD_ROWS;
            let Some(animation) = Animation::of(&row.presence) else {
                continue;
            };
            let style = ui.palette.style(tone(animation, self.room));
            for (line, y) in animation.frame(self.step + i).iter().zip(y..) {
                buf.set_string(x, y, line, style);
            }
            let label = text::fit(&row.agent.label, card_w - 1);
            buf.set_string(x, y + CARD_ROWS - 1, &label, label_style(row, ui));
            let rect = Rect::new(x, y, (card_w - 1) as u16, CARD_ROWS);
            hits.targets
                .push((rect, Target::Agent(row.agent.id.clone())));
        }
    }

    fn lines(&self, ui: &Ui, area: Rect, buf: &mut Buffer, hits: &mut Hits) {
        let lines = usize::from(area.height);
        let width = usize::from(area.width.saturating_sub(1));
        let shown = match self.inside.len() > lines {
            true => lines.saturating_sub(1),
            false => self.inside.len(),
        };
        for ((i, row), y) in self.inside[..shown].iter().enumerate().zip(area.y..) {
            let Some(animation) = Animation::of(&row.presence) else {
                continue;
            };
            let face = text::fit(&animation.face(self.step + i), width);
            buf.set_string(
                area.x,
                y,
                &face,
                ui.palette.style(tone(animation, self.room)),
            );
            let label = text::fit(&row.agent.label, width.saturating_sub(FACE_W));
            let label_x = area.x + FACE_W as u16;
            buf.set_string(label_x, y, &label, label_style(row, ui));
            let rect_w = FACE_W + text::width(&label);
            let rect = Rect::new(area.x, y, rect_w.min(width) as u16, 1);
            hits.targets
                .push((rect, Target::Agent(row.agent.id.clone())));
        }
        let hidden = self.inside.len() - shown;
        if hidden > 0 && lines > 0 {
            let more = text::fit(&format!("+{hidden} more"), width);
            let style = ui.palette.style(Tone::Secondary);
            buf.set_string(area.x, area.y + shown as u16, more, style);
        }
    }
}

/// Cards to a row when `count` cards fit in `area`, or `None` when they don't
/// all fit. Cards fill a row at their widest before they wrap, and narrow only
/// when the rows that fit can't hold them all.
fn cards_per_row(count: usize, area: Rect) -> Option<usize> {
    let width = usize::from(area.width);
    let rows = usize::from(area.height / CARD_ROWS);
    if count == 0 || rows == 0 {
        return None;
    }
    let per_row = count.min(width / MAX_CARD_W).max(count.div_ceil(rows));
    (per_row * MIN_CARD_W <= width).then_some(per_row)
}

/// Working sprites take their room's colour, and idle ones are dimmed.
fn tone(animation: Animation, room: Room) -> Tone {
    match animation {
        Animation::Reading
        | Animation::Sketching
        | Animation::Typing
        | Animation::Testing
        | Animation::Reviewing => Tone::Room(room),
        Animation::Snoozing | Animation::Sipping => Tone::Secondary,
    }
}

/// Bold, and reversed when selected.
fn label_style(row: &Row, ui: &Ui) -> Style {
    match ui.selected.as_ref() == Some(&row.agent.id) {
        true => BOLD.add_modifier(Modifier::REVERSED),
        false => BOLD,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::agent::Agent;
    use crate::run::frame_text;
    use crate::test_utils::{at, edit, edit_done, named, reply};

    #[test]
    fn draw_lists_faces_then_how_many_more_when_cards_dont_fit() {
        let idle = |name| named(name, name, vec![edit(), edit_done(), reply()]);
        let agents: Vec<Agent> = ["Amy", "Bob", "Cy"].map(idle).into();
        let ui = Ui::default();
        let rows = ui.rows(&agents, at("10:05:00"));
        let inside = rows.iter().collect();
        let mut buf = Buffer::empty(Rect::new(0, 0, 14, 2));
        let (room, step) = (Room::Idle, 0);

        Occupants { inside, room, step }.draw(&ui, buf.area, &mut buf, &mut Hits::default());
        assert_eq!(frame_text(&buf), " █--█ Amy\n +2 more\n");
    }

    #[test]
    fn cards_per_row_fills_a_row_then_wraps_then_narrows() {
        let area = |width, height| Rect::new(0, 0, width, height);

        assert_eq!(cards_per_row(2, area(50, 8)), Some(2));
        assert_eq!(cards_per_row(3, area(50, 8)), Some(2));
        assert_eq!(cards_per_row(6, area(50, 8)), Some(3));
        assert_eq!(cards_per_row(2, area(30, 4)), Some(2));
        assert_eq!(cards_per_row(2, area(23, 4)), None);
        assert_eq!(cards_per_row(1, area(50, 3)), None);
    }
}
