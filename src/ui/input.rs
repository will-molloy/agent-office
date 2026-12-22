//! Turns keys and mouse events into messages, using where things were drawn.

use ratatui::crossterm::event::{
    Event, KeyCode, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
};
use std::path::PathBuf;

use ratatui::layout::{Position, Rect};

use crate::ui::state::Msg;

/// Where clickable agents were drawn, by transcript path, and the table's area.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hits {
    pub(super) targets: Vec<(Rect, PathBuf)>,
    pub(super) table: Rect,
}

/// What a key press or mouse event asks for. Only Ctrl+C reads modifiers,
/// and the wheel scrolls only over the table, header included.
pub fn message(event: &Event, hits: &Hits) -> Option<Msg> {
    match event {
        Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => Some(Msg::Quit),
            KeyCode::Char('q') => Some(Msg::Quit),
            KeyCode::Up | KeyCode::Char('k') => Some(Msg::Up),
            KeyCode::Down | KeyCode::Char('j') => Some(Msg::Down),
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
            let hit = |(rect, id): &(Rect, PathBuf)| rect.contains(point).then(|| id.clone());
            let clicked = hits.targets.iter().rev().find_map(hit);
            match mouse.kind {
                MouseEventKind::Down(MouseButton::Left) => Some(Msg::Click(clicked)),
                MouseEventKind::ScrollUp if over_table => Some(Msg::Up),
                MouseEventKind::ScrollDown if over_table => Some(Msg::Down),
                _ => None,
            }
        }
        _ => None,
    }
}

