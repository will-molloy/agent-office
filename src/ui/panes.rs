//! The Details and Help panes, drawn over the middle of the frame.
//!
//! Lines that are too wide end in `…`, and when there are more lines than
//! rows, the last row says how many more there are.

use chrono::Local;
use ratatui::buffer::Buffer;
use ratatui::layout::Constraint;
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Block, Clear, Widget};

use crate::domain::agent::Who;
use crate::domain::metadata::pr::PullRequest;
use crate::domain::metadata::tokens::{self, Totals};
use crate::domain::presence::Thresholds;
use crate::graphics::Protocol;
use crate::text;
use crate::ui::column::{age, status};
use crate::ui::frame::{Spans, fit_spans, put_spans};
use crate::ui::pixel_office::NO_PICTURES;
use crate::ui::rows::Row;
use crate::ui::state::{Pane, Ui};
use crate::ui::theme::{Palette, Tone};

const DETAILS_WIDTH: u16 = 64;
const HELP_WIDTH: u16 = 66;

/// Columns for a field name in Details and a key in Help.
const NAME_WIDTH: usize = 9;
const KEY_WIDTH: usize = 10;

const KEYS: [(&str, &str); 10] = [
    ("q", "quit"),
    (
        "↑ ↓  j k",
        "move through the agents, with ! rows that need attention first",
    ),
    ("← →  h l", "move between the agent, ticket and PR cells"),
    (
        "enter",
        "open the selected PR or ticket, or the agent's details",
    ),
    ("click", "select an agent, or open a ticket or PR cell"),
    ("wheel", "scroll the table"),
    ("s", "cycle the table sort: room, agent, age, recent"),
    ("r", "rescan for transcripts now"),
    ("?", "toggle this help"),
    ("esc", "close a pane"),
];

/// Draws the open pane, with Help naming the graphics `protocol` the office
/// is drawn with. Details shows nothing while no agent is selected.
pub fn draw(pane: Pane, rows: &[Row], ui: &Ui, protocol: Option<Protocol>, buf: &mut Buffer) {
    let (width, title, footer, lines) = match pane {
        Pane::Details => {
            let Some(i) = ui.selected_index(rows) else {
                return;
            };
            let width = DETAILS_WIDTH.min(buf.area.width);
            let title = text::fit(&rows[i].agent.label, usize::from(width.saturating_sub(4)));
            let footer = Some(" enter/esc close ");
            (width, format!(" {title} "), footer, details(&rows[i]))
        }
        Pane::Help => {
            let width = HELP_WIDTH.min(buf.area.width);
            let inner = usize::from(width.saturating_sub(4));
            let lines = help(&ui.thresholds, protocol, inner);
            (width, " Help ".to_owned(), None, lines)
        }
    };
    popup(&title, footer, lines, width, ui.palette, buf);
}

/// The agent's fields, then its recent actions, newest first.
fn details(row: &Row) -> Vec<Spans> {
    let agent = row.agent;
    let kind = match &agent.who {
        Who::Session { .. } => "session".to_owned(),
        Who::Subagent { agent_type, .. } => match agent_type {
            Some(agent_type) => format!("subagent ({agent_type})"),
            None => "subagent".to_owned(),
        },
    };
    let room = row
        .presence
        .room()
        .map(|r| r.title().to_owned())
        .unwrap_or_default();
    let attention = row.presence.attention();
    let attention = attention.map(|n| format!("{}: {}", n.reason.label(), n.detail));
    let tokens = |count: fn(Totals) -> u64| agent.tokens.map(|t| tokens::format(count(t)));
    let fields = [
        ("Kind", Some(kind)),
        ("Project", Some(agent.project.clone())),
        ("Room", Some(room)),
        ("Status", Some(status(&row.presence))),
        ("Age", Some(row.age.map(age).unwrap_or_default())),
        ("Ticket", row.ticket.clone()),
        ("PR", agent.pull_request.as_ref().map(PullRequest::label)),
        ("Model", agent.model.clone()),
        ("Context", tokens(|t| t.context)),
        ("Output", tokens(|t| t.output)),
        ("Stage", agent.stage.clone()),
        ("Attention", attention),
    ];
    let field = |(name, value): (&str, Option<String>)| {
        let name = format!("{name:<NAME_WIDTH$}");
        Some(vec![(name, Tone::Bold), (value?, Tone::Plain)])
    };
    let mut lines: Vec<Spans> = fields.into_iter().filter_map(field).collect();
    lines.push(Vec::new());
    lines.push(vec![("Recent actions".into(), Tone::Bold)]);
    if agent.recent.is_empty() {
        lines.push(vec![("(none yet)".into(), Tone::Secondary)]);
    }
    for summary in agent.recent.iter() {
        let time = summary.at.map_or_else(
            || "--:--:--".to_owned(),
            |t| t.with_timezone(&Local).format("%H:%M:%S").to_string(),
        );
        let label = format!("  {}", summary.label());
        lines.push(vec![(time, Tone::Secondary), (label, Tone::Plain)]);
    }
    lines
}

/// The keys, then notes on how agents move, wrapped to `inner` columns.
fn help(thresholds: &Thresholds, protocol: Option<Protocol>, inner: usize) -> Vec<Spans> {
    let mut lines = Vec::new();
    for (key, what) in KEYS {
        let parts = wrap(what, inner.saturating_sub(KEY_WIDTH));
        for (i, part) in parts.into_iter().enumerate() {
            let key = format!("{:<KEY_WIDTH$}", if i == 0 { key } else { "" });
            lines.push(vec![(key, Tone::Bold), (part, Tone::Plain)]);
        }
    }
    lines.push(Vec::new());
    let notes = [
        format!(
            "Agents waiting on you move to the Idle room after {} and go home after {}.",
            age(thresholds.idle_after),
            age(thresholds.home_after)
        ),
        "Agents waiting on their own tools or background tasks stay at their desks.".to_owned(),
        format!(
            "Quiet agents are flagged stuck? after {} mid-turn, or {} waiting on a tool.",
            age(thresholds.stuck_after),
            age(thresholds.waiting_stuck_after)
        ),
        "Opening a link you pick is the only thing the app does.".to_owned(),
        "The selected agent is outlined in the office.".to_owned(),
        "Start with --no-mouse to select text with the mouse instead.".to_owned(),
        match protocol {
            Some(protocol) => format!(
                "The office is drawn with the {} graphics protocol.",
                protocol.name()
            ),
            None => format!("{NO_PICTURES}."),
        },
    ];
    for note in notes {
        let wrapped = wrap(&note, inner).into_iter();
        lines.extend(wrapped.map(|line| vec![(line, Tone::Secondary)]));
    }
    lines
}

/// Draws a bordered box `width` wide and as tall as its lines, centred in the
/// buffer and fitted to it, with a column of margin inside each side border.
fn popup(
    title: &str,
    footer: Option<&str>,
    mut lines: Vec<Spans>,
    width: u16,
    palette: Palette,
    buf: &mut Buffer,
) {
    let inner = usize::from(width.saturating_sub(4));
    let height = (lines.len() as u16 + 2).min(buf.area.height);
    let rows = usize::from(height.saturating_sub(2));
    if lines.len() > rows && rows > 0 {
        let hidden = lines.len() - (rows - 1);
        lines.truncate(rows - 1);
        lines.push(vec![(format!("+{hidden} more"), Tone::Secondary)]);
    }
    lines.truncate(rows);
    let area = buf
        .area
        .centered(Constraint::Length(width), Constraint::Length(height));

    Clear.render(area, buf);
    Block::bordered().render(area, buf);
    let bold = Style::new().add_modifier(Modifier::BOLD);
    buf.set_string(area.x + 1, area.y, text::fit(title, inner), bold);
    if let Some(footer) = footer.map(|f| text::fit(f, inner)) {
        let x = area.right() - 1 - text::width(&footer) as u16;
        buf.set_string(x, area.bottom() - 1, footer, Style::new());
    }
    for (line, y) in lines.into_iter().zip(area.y + 1..) {
        put_spans(buf, (area.x + 2, y), fit_spans(line, inner), palette);
    }
}

/// Splits `text` into lines of at most `width` columns at spaces. A word
/// wider than `width` is cut with `…`.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split(' ') {
        let line = lines.last_mut().expect("lines starts with one line");
        if line.is_empty() {
            line.push_str(word);
        } else if text::width(line) + 1 + text::width(word) <= width {
            line.push(' ');
            line.push_str(word);
        } else {
            lines.push(word.to_owned());
        }
    }
    lines.iter().map(|line| text::fit(line, width)).collect()
}

#[cfg(test)]
mod tests {
    use ratatui::layout::Rect;

    use super::*;
    use crate::run::frame_text;

    #[test]
    fn wrap_breaks_at_spaces_and_cuts_long_words() {
        let wrap = |text, width| wrap(text, width).join("|");

        assert_eq!(
            wrap("move through the agents", 12),
            "move through|the agents"
        );
        assert_eq!(wrap("a bank-reconciliation", 8), "a|bank…");
    }

    #[test]
    fn help_wraps_its_lines_to_the_pane() {
        let lines = help(&Thresholds::default(), Some(Protocol::Kitty), 36).into_iter();
        let texts: Vec<String> = lines
            .map(|l| l.into_iter().map(|(t, _)| t).collect())
            .collect();

        assert_eq!(
            texts[1..4],
            [
                "↑ ↓  j k  move through the agents,",
                "          with ! rows that need",
                "          attention first"
            ]
        );
        assert_eq!(
            texts[19..21],
            ["Idle room after 1m and go home after", "1h."]
        );
    }

    #[test]
    fn popup_says_how_many_lines_do_not_fit() {
        let lines = (0..10)
            .map(|i| vec![(format!("line {i}"), Tone::Plain)])
            .collect();
        let mut buf = Buffer::empty(Rect::new(0, 0, 20, 6));
        popup(" A long title ", None, lines, 12, Palette::Plain, &mut buf);

        assert_eq!(
            frame_text(&buf),
            "    ┌ A long…──┐\n    │ line 0   │\n    │ line 1   │\n    │ line 2   │\n    │ +7 more  │\n    └──────────┘\n"
        );
    }
}
