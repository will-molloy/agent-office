//! Turns keys and mouse events into messages, using where things were drawn.

use ratatui::crossterm::event::{
    Event, KeyCode, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
};
use ratatui::layout::{Position, Rect};

use crate::ui::state::{Msg, Step, Target};

/// Where click targets were drawn, and the table's area.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hits {
    pub(super) targets: Vec<(Rect, Target)>,
    pub(super) table: Rect,
}

/// What a key press or mouse event asks for. Only Ctrl+C reads modifiers,
/// and the wheel scrolls only over the table, header included.
pub fn message(event: &Event, hits: &Hits) -> Option<Msg> {
    match event {
        Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => Some(Msg::Quit),
            KeyCode::Char('q') => Some(Msg::Quit),
            KeyCode::Up | KeyCode::Char('k') => Some(Msg::Move(Step::Up)),
            KeyCode::Down | KeyCode::Char('j') => Some(Msg::Move(Step::Down)),
            KeyCode::Left | KeyCode::Char('h') => Some(Msg::Left),
            KeyCode::Right | KeyCode::Char('l') => Some(Msg::Right),
            KeyCode::Enter => Some(Msg::Enter),
            KeyCode::Esc => Some(Msg::Close),
            KeyCode::Char('s') => Some(Msg::CycleSort),
            KeyCode::Char('r') => Some(Msg::Rescan),
            KeyCode::Char('?') => Some(Msg::ToggleHelp),
            _ => None,
        },
        Event::Mouse(mouse) => {
            let point = Position::new(mouse.column, mouse.row);
            let over_table = hits.table.contains(point);

            // Later, more specific targets win.
            let hit =
                |(rect, target): &(Rect, Target)| rect.contains(point).then(|| target.clone());
            let clicked = hits.targets.iter().rev().find_map(hit);
            match mouse.kind {
                MouseEventKind::Down(MouseButton::Left) => Some(Msg::Click(clicked)),
                MouseEventKind::ScrollUp if over_table => Some(Msg::Scroll(Step::Up)),
                MouseEventKind::ScrollDown if over_table => Some(Msg::Scroll(Step::Down)),
                _ => None,
            }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use ratatui::buffer::Buffer;
    use ratatui::crossterm::event::KeyCode::Char;
    use ratatui::crossterm::event::MouseEventKind::{Down, ScrollDown, ScrollUp};
    use ratatui::crossterm::event::{KeyEvent, MouseEvent};

    use super::*;
    use crate::ui::frame;
    use crate::ui::state::Ui;

    const NONE: KeyModifiers = KeyModifiers::NONE;
    const CONTROL: KeyModifiers = KeyModifiers::CONTROL;

    #[test]
    fn message_maps_keys_and_ignores_releases() {
        let key = |code, mods| message(&Event::Key(KeyEvent::new(code, mods)), &Hits::default());
        let mut release = KeyEvent::new(Char('q'), NONE);
        release.kind = KeyEventKind::Release;

        assert_eq!(key(Char('k'), NONE), Some(Msg::Move(Step::Up)));
        assert_eq!(key(Char('l'), NONE), Some(Msg::Right));
        assert_eq!(key(Char('c'), NONE), None);
        assert_eq!(key(Char('c'), CONTROL), Some(Msg::Quit));
        assert_eq!(message(&Event::Key(release), &Hits::default()), None);
    }

    #[test]
    fn message_clicks_anywhere_but_scrolls_only_over_the_table() {
        let mut buf = Buffer::empty(Rect::new(0, 0, 40, 10));
        let hits = frame::draw(
            &[],
            &Ui::default(),
            chrono::DateTime::UNIX_EPOCH,
            None,
            Duration::ZERO,
            &mut buf,
        );
        let mouse = |kind, row| {
            let (column, modifiers) = (5, NONE);
            let event = MouseEvent {
                kind,
                column,
                row,
                modifiers,
            };
            message(&Event::Mouse(event), &hits)
        };

        assert_eq!(mouse(Down(MouseButton::Left), 0), Some(Msg::Click(None)));
        assert_eq!(mouse(ScrollDown, 5), Some(Msg::Scroll(Step::Down)));
        assert_eq!(mouse(ScrollUp, 0), None);
    }
}
