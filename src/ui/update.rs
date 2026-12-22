//! Applies the person's messages to what they have picked.

use crate::open_url::SafeUrl;
use crate::ui::rows::Row;
use crate::ui::state::{Cell, Effect, Hint, Msg, Pane, Step, Target, Ui};

/// Applies `msg` to `ui`, given the rows on screen, and returns what the
/// caller must do outside the UI.
///
/// Every message but a scroll clears the hint. Moves work while a pane is
/// open, so the details follow the selection. A click closes an open pane
/// instead of selecting.
pub fn update(ui: &mut Ui, msg: Msg, rows: &[Row]) -> Option<Effect> {
    if !matches!(msg, Msg::Scroll(_)) {
        ui.hint = None;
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
        Msg::ToggleHelp => {
            ui.pane = match ui.pane {
                Some(Pane::Help) => None,
                Some(Pane::Details) | None => Some(Pane::Help),
            }
        }
        Msg::Close => ui.pane = None,
        Msg::Click(_) if ui.pane.is_some() => ui.pane = None,
        Msg::Click(Some(Target::Agent(id))) => ui.selected = Some(id),
        Msg::Click(Some(Target::Cell(id, cell))) => {
            (ui.selected, ui.cell) = (Some(id), cell);
            return enter(ui, rows);
        }
        Msg::Click(None) => {}
    }
    None
}

/// Opens the selected cell's link, or toggles the details pane.
fn enter(ui: &mut Ui, rows: &[Row]) -> Option<Effect> {
    if ui.pane == Some(Pane::Details) {
        ui.pane = None;
        return None;
    }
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
        _ => {
            ui.pane = Some(Pane::Details);
            return None;
        }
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
    use crate::domain::agent::Agent;
    use crate::domain::metadata::pr::PullRequest;
    use crate::domain::metadata::ticket::TicketUrl;
    use crate::test_utils::{at, edit, edit_done, named};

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
    fn update_opens_and_closes_panes() {
        let agent = three();
        let mut ui = Ui::default();
        let rows = ui.rows(&agent, at("10:00:30"));
        let mut step = |msg| {
            let effect = update(&mut ui, msg, &rows);
            (effect, ui.pane, ui.selected.clone())
        };
        let b = || Some(PathBuf::from("b"));
        let click_b = || Msg::Click(Some(Target::Agent("b".into())));

        assert_eq!(step(Msg::Enter), (None, None, None));
        assert_eq!(step(click_b()), (None, None, b()));
        assert_eq!(step(Msg::Enter), (None, Some(Pane::Details), b()));
        assert_eq!(step(Msg::ToggleHelp), (None, Some(Pane::Help), b()));
        assert_eq!(step(Msg::Enter), (None, Some(Pane::Details), b()));
        assert_eq!(step(Msg::Enter), (None, None, b()));
        assert_eq!(step(Msg::ToggleHelp), (None, Some(Pane::Help), b()));
        assert_eq!(step(Msg::Click(None)), (None, None, b()));
        assert_eq!(step(Msg::Rescan), (Some(Effect::Rescan), None, b()));
        assert_eq!(step(Msg::Quit), (Some(Effect::Quit), None, b()));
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
