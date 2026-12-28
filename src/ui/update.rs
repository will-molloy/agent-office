//! Applies the person's messages to what they have picked.

use crate::open_url::SafeUrl;
use crate::ui::rows::Row;
use crate::ui::state::{Cell, Effect, Focus, Hint, Msg, PanGrab, Step, Target, Ui};

/// Applies `msg` to `ui`, given the rows on screen, and returns what the
/// caller must do outside the UI.
///
/// Every message but a scroll clears the hint. A drag moves the divider only
/// between a grab and a release or click. A drag pans the office only between
/// a pan grab and its release, and a click in between selects nothing.
pub fn update(ui: &mut Ui, msg: Msg, rows: &[Row]) -> Option<Effect> {
    if !matches!(msg, Msg::Scroll(_)) {
        ui.hint = None;
    }
    if matches!(msg, Msg::Click(_)) {
        ui.divider_held = false;
    }
    match msg {
        Msg::Quit => return Some(Effect::Quit),
        Msg::Rescan => return Some(Effect::Rescan),
        Msg::Move(step) | Msg::Scroll(step) => {
            if let Some(last) = rows.len().checked_sub(1) {
                let current = ui.selected_index(rows).unwrap_or(0);
                let next = match step {
                    Step::Up => current.saturating_sub(1),
                    Step::Down => (current + 1).min(last),
                };
                ui.selected = Some(rows[next].agent.id.clone());
            }
        }
        Msg::Left => shift(ui, rows, -1),
        Msg::Right => shift(ui, rows, 1),
        Msg::Enter => return enter(ui, rows),
        Msg::CycleSort => ui.sort = ui.sort.next(),
        Msg::Click(_) if ui.pan_grab.is_some() => {}
        Msg::Click(Some(Target::Agent(id))) => ui.selected = Some(id),
        Msg::Click(Some(Target::Cell(id, cell))) => {
            (ui.selected, ui.cell) = (Some(id), cell);
            return enter(ui, rows);
        }
        Msg::Click(None) => {}
        Msg::Zoom(steps, at, drawn) => {
            let view = ui.view.unwrap_or(drawn);
            ui.view = Some(view.zoomed(view.zoom.stepped(steps), at));
        }
        Msg::Pan(dx, dy, drawn) => ui.view = Some(ui.view.unwrap_or(drawn).panned(dx, dy)),
        Msg::SwitchFocus => {
            ui.focus = match ui.focus {
                Focus::Table => Focus::Rooms,
                Focus::Rooms => Focus::Table,
            }
        }
        Msg::GrabDivider => ui.divider_held = true,
        Msg::DragDivider(split) if ui.divider_held => ui.split = split,
        Msg::DragDivider(_) => {}
        Msg::ReleaseDivider => ui.divider_held = false,
        Msg::GrabPan(at, picture) => {
            let (area, view) = (picture.area, ui.view.unwrap_or(picture.view));
            ui.pan_grab = Some(PanGrab { at, area, view });
        }
        Msg::DragPan(to) => {
            if let Some(grab) = ui.pan_grab {
                let across = |from: u16, to: u16, size: u16| {
                    (i32::from(to) - i32::from(from)) * 1000 / i32::from(size.max(1))
                };
                let (dx, dy) = (
                    across(grab.at.x, to.x, grab.area.width),
                    across(grab.at.y, to.y, grab.area.height),
                );
                ui.view = Some(grab.view.panned(dx, dy));
            }
        }
        Msg::ReleasePan => ui.pan_grab = None,
    }
    None
}

/// Opens the selected Ticket or PR cell's link. Any other cell does nothing.
fn enter(ui: &mut Ui, rows: &[Row]) -> Option<Effect> {
    let row = &rows[ui.selected_index(rows)?];
    let url = match (ui.cell_in(row), &row.agent.pull_request, &row.ticket) {
        (Cell::PullRequest, Some(pull_request), _) => pull_request.url.clone(),
        (Cell::Ticket, _, Some(key)) => match &ui.ticket_url {
            Some(template) => template.url(key),
            None => {
                ui.hint = Some(Hint::NoTicketUrl);
                return None;
            }
        },
        _ => return None,
    };
    let opened = SafeUrl::parse(&url).map(Effect::Open);
    if opened.is_none() {
        ui.hint = Some(Hint::CouldNotOpen);
    }
    opened
}

/// Moves to the next filled cell in the selected row by `delta`, else keeps
/// the cell the selection is on.
fn shift(ui: &mut Ui, rows: &[Row], delta: isize) {
    let Some(row) = ui.selected_index(rows).map(|i| &rows[i]) else {
        return;
    };
    let current = ui.cell_in(row);
    let from = Cell::ALL.iter().position(|&c| c == current).unwrap_or(0);
    let walk = std::iter::successors(from.checked_add_signed(delta), |i| {
        i.checked_add_signed(delta)
    });
    let mut cells = walk.map_while(|i| Cell::ALL.get(i));
    ui.cell = cells.find(|c| c.filled(row)).copied().unwrap_or(current);
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use ratatui::layout::{Position, Rect};

    use crate::domain::agent::Agent;
    use crate::domain::metadata::pr::PullRequest;
    use crate::domain::metadata::ticket::TicketUrl;
    use crate::scene::anchor::Anchor;
    use crate::scene::view::{Pan, View};
    use crate::scene::zoom::Zoom;
    use crate::test_utils::{at, edit, edit_done, named};
    use crate::ui::divider::Split;
    use crate::ui::state::Picture;

    /// Working agents at paths `a`, `b` and `c`, on a branch with a ticket.
    fn three() -> Vec<Agent> {
        let working = |id| named(id, id, vec![edit(), edit_done()]);
        vec![working("a"), working("b"), working("c")]
    }

    #[test]
    fn update_moves_within_the_rows_and_reconcile_repairs_the_selection() {
        let agent = three();
        let mut ui = Ui::default();
        let rows = ui.rows(&agent, at("10:00:30"));
        let selected = |ui: &Ui| ui.selected.clone().unwrap();

        ui.reconcile(&rows);
        assert_eq!(selected(&ui), PathBuf::from("a"));
        update(&mut ui, Msg::Move(Step::Up), &rows);
        assert_eq!(selected(&ui), PathBuf::from("a"));
        for _ in 0..3 {
            update(&mut ui, Msg::Scroll(Step::Down), &rows);
        }
        assert_eq!(selected(&ui), PathBuf::from("c"));
        ui.reconcile(&rows[..2]);
        assert_eq!(selected(&ui), PathBuf::from("a"));
        ui.reconcile(&[]);
        assert_eq!(ui.selected, None);
    }

    #[test]
    fn update_zooms_between_the_fit_and_the_deepest_zoom_about_the_pointer() {
        let mut ui = Ui::default();
        let top_left = Anchor { x: 0, y: 0 };
        let far = Anchor { x: 1000, y: 1000 };
        let mut zoom = |msg: Msg, times| {
            (0..times).for_each(|_| _ = update(&mut ui, msg.clone(), &[]));
            ui.view.unwrap()
        };

        assert_eq!(zoom(Msg::Zoom(-1, top_left, View::FIT), 1), View::FIT);
        let deep = zoom(Msg::Zoom(1, far, View::FIT), 40);
        assert_eq!(deep.zoom, Zoom::MAX);
        assert_eq!(zoom(Msg::Zoom(-1, top_left, View::FIT), 40), View::FIT);
    }

    #[test]
    fn update_zooms_from_the_view_drawn_until_the_person_has_picked_one() {
        let mut ui = Ui::default();
        let framed = View::centred(Zoom::FRAMED_MAX, (0.5, 0.6));
        let at = Anchor { x: 300, y: 700 };
        let once = framed.zoomed(Zoom::FRAMED_MAX.stepped(2), at);
        let twice = once.zoomed(once.zoom.stepped(2), at);

        update(&mut ui, Msg::Zoom(2, at, framed), &[]);
        assert_eq!(ui.view, Some(once));
        update(&mut ui, Msg::Zoom(2, at, framed), &[]);
        assert_eq!(ui.view, Some(twice));
    }

    #[test]
    fn update_pans_by_keys_from_the_view_drawn_and_switches_focus() {
        let mut ui = Ui::default();
        let framed = View::centred(Zoom::FRAMED_MAX, (0.5, 0.5));

        update(&mut ui, Msg::SwitchFocus, &[]);
        update(&mut ui, Msg::Pan(-100, 0, framed), &[]);
        update(&mut ui, Msg::Pan(0, 100, framed), &[]);

        assert_eq!(ui.focus, Focus::Rooms);
        assert_eq!(ui.view, Some(framed.panned(-100, 100)));
        update(&mut ui, Msg::SwitchFocus, &[]);
        assert_eq!(ui.focus, Focus::Table);
    }

    #[test]
    fn update_pans_by_the_drag_in_cells_only_while_the_pan_is_held() {
        let zoom = Zoom::FIT.stepped(4);
        let pan = Pan { x: -250, y: -250 };
        let view = View { zoom, pan };
        let mut ui = Ui {
            view: Some(view),
            ..Ui::default()
        };
        let area = Rect::new(10, 2, 40, 10);
        let picture = Picture { area, view };
        let at = Position::new;
        let mut step = |msg| {
            update(&mut ui, msg, &[]);
            (ui.view.unwrap().pan, ui.pan_grab.is_some())
        };

        assert_eq!(
            step(Msg::DragPan(at(30, 7))),
            (Pan { x: -250, y: -250 }, false)
        );
        assert_eq!(
            step(Msg::GrabPan(at(30, 7), picture)),
            (Pan { x: -250, y: -250 }, true)
        );

        // Dragging 4 cells right and 3 down moves 100 and 300 thousandths,
        // and the picture's top edge stops at the panel's.
        assert_eq!(
            step(Msg::DragPan(at(34, 10))),
            (Pan { x: -150, y: 0 }, true)
        );
        assert_eq!(
            step(Msg::DragPan(at(0, 0))),
            (Pan { x: -1000, y: -950 }, true)
        );
        assert_eq!(
            step(Msg::DragPan(at(32, 8))),
            (Pan { x: -200, y: -150 }, true)
        );
        assert_eq!(step(Msg::ReleasePan), (Pan { x: -200, y: -150 }, false));
        assert_eq!(
            step(Msg::DragPan(at(34, 10))),
            (Pan { x: -200, y: -150 }, false)
        );
    }

    #[test]
    fn update_does_not_pan_a_fit_view_and_ignores_clicks_during_a_pan() {
        let mut ui = Ui::default();
        let picture = Picture {
            area: Rect::new(0, 0, 40, 10),
            view: View::FIT,
        };
        let agent = three();
        let rows = ui.rows(&agent, at("10:00:30"));
        ui.reconcile(&rows);
        let click = Msg::Click(Some(Target::Agent(PathBuf::from("b"))));

        update(&mut ui, Msg::GrabPan(Position::new(5, 5), picture), &rows);
        update(&mut ui, Msg::DragPan(Position::new(25, 8)), &rows);
        update(&mut ui, click.clone(), &rows);

        assert_eq!(ui.view, Some(View::FIT));
        assert_eq!(ui.selected, Some(PathBuf::from("a")));

        update(&mut ui, Msg::ReleasePan, &rows);
        update(&mut ui, click, &rows);

        assert_eq!(ui.selected, Some(PathBuf::from("b")));
    }

    #[test]
    fn update_moves_the_divider_only_while_it_is_held() {
        let mut ui = Ui::default();
        let mut drag = |msg| {
            update(&mut ui, msg, &[]);
            (ui.split, ui.divider_held)
        };
        let to = |rows| Msg::DragDivider(Split::Office(rows));

        assert_eq!(drag(to(15)), (Split::Even, false));
        assert_eq!(drag(Msg::GrabDivider), (Split::Even, true));
        assert_eq!(drag(to(15)), (Split::Office(15), true));
        assert_eq!(drag(Msg::ReleaseDivider), (Split::Office(15), false));
        assert_eq!(drag(to(21)), (Split::Office(15), false));
        assert_eq!(drag(Msg::GrabDivider), (Split::Office(15), true));
        assert_eq!(drag(Msg::Click(None)), (Split::Office(15), false));
    }

    #[test]
    fn update_selects_a_clicked_agent_and_returns_effects() {
        let agent = three();
        let mut ui = Ui::default();
        let rows = ui.rows(&agent, at("10:00:30"));
        let mut step = |msg| {
            let effect = update(&mut ui, msg, &rows);
            (effect, ui.selected.clone())
        };
        let b = || Some(PathBuf::from("b"));
        let click_b = || Msg::Click(Some(Target::Agent("b".into())));

        assert_eq!(step(Msg::Enter), (None, None));
        assert_eq!(step(click_b()), (None, b()));
        assert_eq!(step(Msg::Enter), (None, b()));
        assert_eq!(step(Msg::Click(None)), (None, b()));
        assert_eq!(step(Msg::Rescan), (Some(Effect::Rescan), b()));
        assert_eq!(step(Msg::Quit), (Some(Effect::Quit), b()));
    }

    #[test]
    fn update_walks_the_filled_cells_and_opens_their_links() {
        let mut agent = three();
        let url = "https://github.com/acme/app/pull/7".to_owned();
        agent[0].pull_request = Some(PullRequest { number: 7, url });
        (agent[1].branch, agent[1].folder) = (None, None);
        let mut ui = Ui::default();
        let rows = ui.rows(&agent, at("10:00:30"));
        ui.reconcile(&rows);
        let mut step = |msg| {
            let effect = update(&mut ui, msg, &rows);
            (effect, ui.cell, ui.hint)
        };
        let open = |url| Some(Effect::Open(SafeUrl::parse(url).unwrap()));
        let pull_request = open("https://github.com/acme/app/pull/7");
        let no_url = Some(Hint::NoTicketUrl);

        assert_eq!(step(Msg::Right), (None, Cell::Ticket, None));
        assert_eq!(step(Msg::Enter), (None, Cell::Ticket, no_url));
        assert_eq!(step(Msg::Scroll(Step::Up)), (None, Cell::Ticket, no_url));
        assert_eq!(step(Msg::Right), (None, Cell::PullRequest, None));
        assert_eq!(step(Msg::Right), (None, Cell::PullRequest, None));
        assert_eq!(step(Msg::Enter), (pull_request, Cell::PullRequest, None));
        assert_eq!(step(Msg::Move(Step::Down)), (None, Cell::PullRequest, None));
        assert_eq!(step(Msg::Left), (None, Cell::Agent, None));
        ui.ticket_url = TicketUrl::new("https://tracker.example.com/{key}").ok();
        let click = Msg::Click(Some(Target::Cell("a".into(), Cell::Ticket)));
        assert_eq!(
            update(&mut ui, click, &rows),
            open("https://tracker.example.com/ABC-123")
        );
        assert_eq!((ui.selected, ui.cell), (Some("a".into()), Cell::Ticket));
    }
}
