//! Turns keys and mouse events into messages, using where things were drawn.

use ratatui::crossterm::event::{
    Event, KeyCode, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
};
use ratatui::layout::{Position, Rect};

use crate::scene::anchor::Anchor;
use crate::scene::view::View;
use crate::ui::divider::Divider;
use crate::ui::state::{Msg, Picture, Step, Target};

/// Where click targets were drawn, the table's area, and each room's picture
/// while the office is drawn as pictures.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hits {
    pub(super) targets: Vec<(Rect, Target)>,
    pub(super) table: Rect,
    pub(super) pictures: Vec<Picture>,

    /// The middle of the selected agent in its picture, while it shows, and
    /// the view that picture was drawn at.
    pub(super) selected: Option<(Anchor, View)>,

    /// The office's bottom edge, while the office shows.
    pub(super) divider: Option<Divider>,
}

impl Hits {
    fn picture_at(&self, point: Position) -> Option<&Picture> {
        self.pictures.iter().find(|p| p.area.contains(point))
    }

    /// The point a key zooms about, and the view it was drawn at: under the
    /// `pointer` when it is over a picture, else the selected agent, else
    /// the middle of the first picture. `None` without pictures.
    fn zoom_point(&self, pointer: Option<Position>) -> Option<(Anchor, View)> {
        let pointed = pointer.and_then(|point| {
            let picture = self.picture_at(point)?;
            Some((Anchor::of(point, picture.area), picture.view))
        });
        let middle = || {
            let first = self.pictures.first()?;
            Some((Anchor { x: 500, y: 500 }, first.view))
        };
        pointed.or(self.selected).or_else(middle)
    }
}

/// What a key press or mouse event asks for, with the `pointer` where the
/// mouse last was.
///
/// Only Ctrl+C and Ctrl+7, which is how terminals send Ctrl+-, read
/// modifiers. The wheel scrolls over the table, header included, and zooms
/// over the office's pictures, about the point under the pointer. The left
/// button presses, drags and releases the divider. The middle button presses,
/// drags and releases the pan over a picture.
pub fn message(event: &Event, hits: &Hits, pointer: Option<Position>) -> Option<Msg> {
    let zoom = |msg: fn(Anchor, View) -> Msg| hits.zoom_point(pointer).map(|(at, v)| msg(at, v));
    match event {
        Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => Some(Msg::Quit),
            KeyCode::Char('q') => Some(Msg::Quit),
            KeyCode::Up | KeyCode::Char('k') => Some(Msg::Move(Step::Up)),
            KeyCode::Down | KeyCode::Char('j') => Some(Msg::Move(Step::Down)),
            KeyCode::Left | KeyCode::Char('h') => Some(Msg::Left),
            KeyCode::Right | KeyCode::Char('l') => Some(Msg::Right),
            KeyCode::Enter => Some(Msg::Enter),
            KeyCode::Char('s') => Some(Msg::CycleSort),
            KeyCode::Char('r') => Some(Msg::Rescan),
            KeyCode::Char('+' | '=') => zoom(Msg::ZoomIn),
            KeyCode::Char('-' | '_') => zoom(Msg::ZoomOut),
            KeyCode::Char('7') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                zoom(Msg::ZoomOut)
            }
            _ => None,
        },
        Event::Mouse(mouse) => {
            let point = Position::new(mouse.column, mouse.row);
            let over_table = hits.table.contains(point);
            let picture = hits.picture_at(point);
            let grabbed = hits.divider.is_some_and(|divider| divider.grabs(point));

            // Later, more specific targets win.
            let hit =
                |(rect, target): &(Rect, Target)| rect.contains(point).then(|| target.clone());
            let clicked = hits.targets.iter().rev().find_map(hit);
            match mouse.kind {
                MouseEventKind::Down(MouseButton::Left) if grabbed => Some(Msg::GrabDivider),
                MouseEventKind::Down(MouseButton::Left) => Some(Msg::Click(clicked)),
                MouseEventKind::Drag(MouseButton::Left) => hits
                    .divider
                    .map(|divider| Msg::DragDivider(divider.dragged_to(mouse.row))),
                MouseEventKind::Up(MouseButton::Left) => Some(Msg::ReleaseDivider),
                MouseEventKind::Down(MouseButton::Middle) => {
                    picture.map(|p| Msg::GrabPan(point, *p))
                }
                MouseEventKind::Drag(MouseButton::Middle) => Some(Msg::DragPan(point)),
                MouseEventKind::Up(MouseButton::Middle) => Some(Msg::ReleasePan),
                MouseEventKind::ScrollUp if over_table => Some(Msg::Scroll(Step::Up)),
                MouseEventKind::ScrollDown if over_table => Some(Msg::Scroll(Step::Down)),
                MouseEventKind::ScrollUp if picture.is_some() => {
                    picture.map(|p| Msg::ZoomIn(Anchor::of(point, p.area), p.view))
                }
                MouseEventKind::ScrollDown if picture.is_some() => {
                    picture.map(|p| Msg::ZoomOut(Anchor::of(point, p.area), p.view))
                }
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
    use ratatui::crossterm::event::MouseEventKind::{Down, ScrollDown, ScrollUp, Up};
    use ratatui::crossterm::event::{KeyEvent, MouseEvent};

    use super::*;
    use crate::scene::zoom::Zoom;
    use crate::ui::divider::Split;
    use crate::ui::frame;
    use crate::ui::state::Ui;

    const NONE: KeyModifiers = KeyModifiers::NONE;
    const CONTROL: KeyModifiers = KeyModifiers::CONTROL;

    #[test]
    fn message_maps_keys_and_ignores_releases() {
        let hits = Hits::default();
        let key = |code, mods| message(&Event::Key(KeyEvent::new(code, mods)), &hits, None);
        let mut release = KeyEvent::new(Char('q'), NONE);
        release.kind = KeyEventKind::Release;

        assert_eq!(key(Char('k'), NONE), Some(Msg::Move(Step::Up)));
        assert_eq!(key(Char('l'), NONE), Some(Msg::Right));
        assert_eq!(key(Char('c'), NONE), None);
        assert_eq!(key(Char('c'), CONTROL), Some(Msg::Quit));
        assert_eq!(message(&Event::Key(release), &hits, None), None);
    }

    #[test]
    fn message_zooms_with_keys_about_the_pointer_then_the_selected_agent() {
        let [whole, framed] = pictures();
        let selected = (Anchor { x: 300, y: 600 }, framed.view);
        let mut hits = Hits {
            pictures: vec![whole, framed],
            selected: Some(selected),
            ..Hits::default()
        };
        let key = |hits: &Hits, code, mods, pointer| {
            message(&Event::Key(KeyEvent::new(Char(code), mods)), hits, pointer)
        };
        let over = Some(Position::new(0, 1));
        let away = Some(Position::new(0, 9));
        let pointed = Anchor { x: 50, y: 100 };
        let zoomed_in = Some(Msg::ZoomIn(selected.0, selected.1));
        let zoomed_out = Some(Msg::ZoomOut(selected.0, selected.1));

        assert_eq!(
            key(&hits, '+', CONTROL, over),
            Some(Msg::ZoomIn(pointed, whole.view))
        );
        assert_eq!(key(&hits, '=', CONTROL, away), zoomed_in);
        assert_eq!(key(&hits, '+', NONE, None), zoomed_in);
        assert_eq!(key(&hits, '-', NONE, None), zoomed_out);
        assert_eq!(key(&hits, '7', CONTROL, None), zoomed_out);
        hits.selected = None;
        assert_eq!(
            key(&hits, '+', NONE, None),
            Some(Msg::ZoomIn(Anchor { x: 500, y: 500 }, whole.view))
        );
        assert_eq!(key(&Hits::default(), '+', NONE, None), None);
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
            message(&Event::Mouse(event), &hits, None)
        };

        assert_eq!(mouse(Down(MouseButton::Left), 0), Some(Msg::Click(None)));
        assert_eq!(mouse(ScrollDown, 5), Some(Msg::Scroll(Step::Down)));
        assert_eq!(mouse(ScrollUp, 0), None);
    }

    #[test]
    fn message_grabs_drags_and_releases_the_divider_with_the_left_button() {
        let hits = Hits {
            divider: Some(Divider::new(Rect::new(1, 1, 38, 28), 11, 11)),
            ..Hits::default()
        };
        let mouse = |kind, row| {
            let (column, modifiers) = (5, NONE);
            let event = MouseEvent {
                kind,
                column,
                row,
                modifiers,
            };
            message(&Event::Mouse(event), &hits, None)
        };
        let drag = MouseEventKind::Drag(MouseButton::Left);
        let left = MouseButton::Left;

        assert_eq!(mouse(Down(left), 11), Some(Msg::GrabDivider));
        assert_eq!(mouse(Down(left), 12), Some(Msg::Click(None)));
        assert_eq!(mouse(drag, 16), Some(Msg::DragDivider(Split::Office(17))));
        assert_eq!(mouse(Up(left), 16), Some(Msg::ReleaseDivider));
    }

    /// Two pictures side by side, the first at the whole room and the second framed.
    fn pictures() -> [Picture; 2] {
        [
            Picture {
                area: Rect::new(0, 1, 10, 5),
                view: View::FIT,
            },
            Picture {
                area: Rect::new(10, 1, 30, 5),
                view: View::centred(Zoom::FRAMED_MAX, (0.5, 0.6)),
            },
        ]
    }

    #[test]
    fn message_zooms_with_the_wheel_over_the_pictures_only() {
        let [whole, framed] = pictures();
        let hits = Hits {
            pictures: vec![whole, framed],
            table: Rect::new(0, 6, 40, 4),
            ..Hits::default()
        };
        let wheel = |kind, column, row| {
            let modifiers = NONE;
            let event = MouseEvent {
                kind,
                column,
                row,
                modifiers,
            };
            message(&Event::Mouse(event), &hits, None)
        };
        let at = |x, y| Anchor { x, y };

        assert_eq!(
            wheel(ScrollUp, 0, 1),
            Some(Msg::ZoomIn(at(50, 100), whole.view))
        );
        assert_eq!(
            wheel(ScrollDown, 9, 5),
            Some(Msg::ZoomOut(at(950, 900), whole.view))
        );
        assert_eq!(
            wheel(ScrollUp, 25, 3),
            Some(Msg::ZoomIn(at(516, 500), framed.view))
        );
        assert_eq!(wheel(ScrollDown, 5, 6), Some(Msg::Scroll(Step::Down)));
        assert_eq!(wheel(ScrollUp, 5, 0), None);
    }

    #[test]
    fn message_grabs_drags_and_releases_a_pan_with_the_middle_button() {
        let [whole, framed] = pictures();
        let hits = Hits {
            pictures: vec![whole, framed],
            table: Rect::new(0, 6, 40, 4),
            ..Hits::default()
        };
        let mouse = |kind, column, row| {
            let modifiers = NONE;
            let event = MouseEvent {
                kind,
                column,
                row,
                modifiers,
            };
            message(&Event::Mouse(event), &hits, None)
        };
        let middle = MouseButton::Middle;
        let at = Position::new;

        assert_eq!(
            mouse(Down(middle), 25, 3),
            Some(Msg::GrabPan(at(25, 3), framed))
        );
        assert_eq!(mouse(Down(middle), 5, 8), None);
        assert_eq!(
            mouse(MouseEventKind::Drag(middle), 30, 4),
            Some(Msg::DragPan(at(30, 4)))
        );
        assert_eq!(mouse(Up(middle), 30, 4), Some(Msg::ReleasePan));
    }
}
