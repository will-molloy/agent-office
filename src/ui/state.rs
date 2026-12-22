//! The UI's state, the messages that change it, and what they ask the caller
//! to do.
//!
//! `update` applies one message and returns what the caller must do outside
//! the UI. `reconcile` keeps the selection on a row after the rows change.

use std::path::PathBuf;

use crate::domain::presence::Thresholds;
use crate::ui::rows::{Row, Sort};
use crate::ui::theme::Palette;

/// A pane drawn over the office and table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pane {
    /// The selected agent's details. Nothing shows while no agent is selected.
    Details,
    Help,
}

/// What the person asked for, from a key or the mouse.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    Quit,
    Up,
    Down,
    Enter,
    CycleSort,
    Rescan,
    ToggleHelp,
    Close,

    /// A click, with the transcript path of the agent drawn there, if any.
    Click(Option<PathBuf>),
}

/// What the caller must do after an update.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    Quit,
    Rescan,
}

/// What the person has picked, and the settings the view is drawn with.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ui {
    pub sort: Sort,
    pub pane: Option<Pane>,

    /// The selected agent, by transcript path.
    pub selected: Option<PathBuf>,
    pub thresholds: Thresholds,
    pub palette: Palette,
}

impl Ui {
    /// The selected agent's position in `rows`.
    pub fn selected_index(&self, rows: &[Row]) -> Option<usize> {
        let id = self.selected.as_ref()?;
        rows.iter().position(|r| &r.agent.id == id)
    }

    /// Moves the selection to the first row when its agent is gone.
    pub fn reconcile(&mut self, rows: &[Row]) {
        if self.selected_index(rows).is_none() {
            self.selected = rows.first().map(|r| r.agent.id.clone());
        }
    }
}

/// Applies `msg` to `ui`, given the rows on screen.
///
/// Moves work while a pane is open, so the details follow the selection. A
/// click closes an open pane instead of selecting.
pub fn update(ui: &mut Ui, msg: Msg, rows: &[Row]) -> Option<Effect> {
    match msg {
        Msg::Quit => return Some(Effect::Quit),
        Msg::Rescan => return Some(Effect::Rescan),
        Msg::Up | Msg::Down => {
            if let Some(last) = rows.len().checked_sub(1) {
                let current = ui.selected_index(rows).unwrap_or(0);
                let next = match msg {
                    Msg::Up => current.saturating_sub(1),
                    _ => (current + 1).min(last),
                };
                ui.selected = Some(rows[next].agent.id.clone());
            }
        }
        Msg::Enter => {
            ui.pane = match ui.pane {
                Some(Pane::Details) => None,
                _ if ui.selected_index(rows).is_some() => Some(Pane::Details),
                pane => pane,
            }
        }
        Msg::CycleSort => ui.sort = ui.sort.next(),
        Msg::ToggleHelp => {
            ui.pane = match ui.pane {
                Some(Pane::Help) => None,
                Some(Pane::Details) | None => Some(Pane::Help),
            }
        }
        Msg::Close => ui.pane = None,
        Msg::Click(_) if ui.pane.is_some() => ui.pane = None,
        Msg::Click(Some(id)) => ui.selected = Some(id),
        Msg::Click(None) => {}
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::agent::Agent;
    use crate::test_utils::{at, edit, edit_done, named};

    /// Working agents at paths `a`, `b` and `c`.
    fn three() -> Vec<Agent> {
        let working = |id| named(id, id, vec![edit(), edit_done()]);
        vec![working("a"), working("b"), working("c")]
    }

    #[test]
    fn update_moves_within_the_rows_and_reconcile_repairs_the_selection() {
        let agents = three();
        let mut ui = Ui::default();
        let rows = ui.rows(&agents, at("10:00:30"));
        let selected = |ui: &Ui| ui.selected.clone().unwrap();

        ui.reconcile(&rows);
        assert_eq!(selected(&ui), PathBuf::from("a"));
        update(&mut ui, Msg::Up, &rows);
        assert_eq!(selected(&ui), PathBuf::from("a"));
        for _ in 0..3 {
            update(&mut ui, Msg::Down, &rows);
        }
        assert_eq!(selected(&ui), PathBuf::from("c"));
        ui.reconcile(&rows[..2]);
        assert_eq!(selected(&ui), PathBuf::from("a"));
        ui.reconcile(&[]);
        assert_eq!(ui.selected, None);
    }

    #[test]
    fn update_opens_and_closes_panes() {
        let agents = three();
        let mut ui = Ui::default();
        let rows = ui.rows(&agents, at("10:00:30"));
        let mut step = |msg| {
            let effect = update(&mut ui, msg, &rows);
            (effect, ui.pane, ui.selected.clone())
        };
        let b = || Some(PathBuf::from("b"));
        let click_b = || Msg::Click(b());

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
}
