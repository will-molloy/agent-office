//! The agent table: which columns fit, how wide each is, and which rows show.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

use crate::text;
use crate::ui::column::Column;
use crate::ui::input::Hits;
use crate::ui::rows::Row;
use crate::ui::state::{Cell, Target, Ui};
use crate::ui::theme::Tone;

/// Shown under the header when there are no agents.
const EMPTY: &str = " No agents active in the window. Press r to rescan.";

/// Columns between cells.
const GAP: usize = 2;

/// Narrowest the Agent and Last action columns get before other columns drop.
const MIN_FLEXIBLE: usize = 12;

/// Narrowest the Agent and Last action columns shrink to once nothing can drop.
const MIN_SHRUNK: usize = 4;

/// Draws the table of `rows` that fits `area`, with a marker column that
/// flags agents needing attention with `!` and a gap on the left, scrolled to
/// keep the selection in view. The header is underlined. A selected row is
/// reversed and bold, without its cells' own styles except the attention
/// reason, and the cell the selection is on is bold and underlined instead.
/// Filled Ticket and PR cells are click targets over their row's.
pub fn draw(rows: &[Row], ui: &Ui, area: Rect, buf: &mut Buffer, hits: &mut Hits) {
    hits.table = area;
    if area.height == 0 {
        return;
    }
    let header = Column::ALL.map(|c| match c.spec() {
        (name, Some(sort), _) if sort == ui.sort => (format!("{name} ▼"), Tone::Bold),
        (name, ..) => (name.to_owned(), Tone::Bold),
    });
    let cells: Vec<_> = rows
        .iter()
        .map(|r| Column::ALL.map(|c| c.cell(r)))
        .collect();
    let natural: Vec<usize> = (0..Column::ALL.len())
        .map(|i| {
            let widest = cells.iter().map(|row| text::width(&row[i].0)).max();
            widest.unwrap_or(0).max(text::width(&header[i].0))
        })
        .collect();
    let filled = |i: usize| cells.iter().any(|row| !row[i].0.is_empty());
    let shown = (0..Column::ALL.len()).filter(|&i| !Column::ALL[i].optional() || filled(i));
    let width = usize::from(area.width);
    let mut x = 2;
    let mut placed = Vec::new();
    for (i, w) in layout(shown.collect(), &natural, width.saturating_sub(2)) {
        let w = w.min(width.saturating_sub(x));
        if w > 0 {
            placed.push((i, area.x + x as u16, w));
        }
        x += w + GAP;
    }
    let line = |y: u16| Rect::new(area.x, y, area.width, 1);

    buf.set_style(
        line(area.y),
        Style::new().add_modifier(Modifier::UNDERLINED),
    );
    for &(i, x, w) in &placed {
        let (text, tone) = &header[i];
        buf.set_string(x, area.y, text::fit(text, w), ui.palette.style(*tone));
    }
    if rows.is_empty() && area.height > 1 {
        let empty = text::fit(EMPTY, width);
        buf.set_string(area.x, area.y + 1, empty, ui.palette.style(Tone::Secondary));
    }
    let visible = usize::from(area.height) - 1;
    let selected = ui.selected_index(rows);
    let first = match selected {
        Some(i) if i >= visible => i + 1 - visible,
        _ => 0,
    };
    let reversed = Style::new().add_modifier(Modifier::REVERSED);
    let picked = Style::new()
        .add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
        .remove_modifier(Modifier::REVERSED);
    let shown = rows.iter().zip(&cells).enumerate().skip(first);
    for ((i, (row, cells)), y) in shown.take(visible).zip(area.y + 1..) {
        let id = || row.agent.id.clone();
        hits.targets.push((line(y), Target::Agent(id())));
        let selected = Some(i) == selected;
        if selected {
            buf.set_style(line(y), reversed);
        }
        if row.presence.attention().is_some() && area.width > 0 {
            buf.set_string(area.x, y, "!", ui.palette.style(Tone::Attention));
        }
        for &(column, x, w) in &placed {
            let (text, tone) = &cells[column];
            let column = Column::ALL[column];
            let style = match (selected, tone) {
                _ if selected && column == ui.cell_in(row).column() => picked,
                (true, Tone::Attention) => ui.palette.style(*tone).add_modifier(Modifier::REVERSED),
                (true, _) => reversed.add_modifier(Modifier::BOLD),
                (false, _) => ui.palette.style(*tone),
            };
            let rect = Rect::new(x, y, w as u16, 1);
            buf.set_style(rect, style);
            buf.set_string(x, y, text::fit(text, w), style);
            let link = |c: &&Cell| *c != &Cell::Agent && c.column() == column && c.filled(row);
            if let Some(&cell) = Cell::ALL.iter().find(link) {
                hits.targets.push((rect, Target::Cell(id(), cell)));
            }
        }
    }
}

/// The index and width of each of the `shown` columns that fits, from the
/// columns' natural widths.
///
/// While even their floors don't fit in `available`, the column with the
/// highest drop rank drops. Then the Agent and Last action columns shrink,
/// widest first, and Last action takes any spare width.
fn layout(mut shown: Vec<usize>, natural: &[usize], available: usize) -> Vec<(usize, usize)> {
    let rank = |i: usize| Column::ALL[i].spec().2;
    let floor = |i: usize| match rank(i) {
        None => natural[i].min(MIN_FLEXIBLE),
        Some(_) => natural[i],
    };
    let gaps = |n: usize| GAP * n.saturating_sub(1);
    while shown.iter().map(|&i| floor(i)).sum::<usize>() + gaps(shown.len()) > available {
        let ranked = shown.iter().enumerate();
        let Some((_, pos)) = ranked.filter_map(|(pos, &i)| Some((rank(i)?, pos))).max() else {
            break;
        };
        shown.remove(pos);
    }
    let mut widths: Vec<usize> = shown.iter().map(|&i| natural[i]).collect();
    let mut total = widths.iter().sum::<usize>() + gaps(shown.len());
    let flexible = |p: usize| rank(shown[p]).is_none();
    while total > available {
        let shrinkable = (0..shown.len()).filter(|&p| flexible(p) && widths[p] > MIN_SHRUNK);
        let Some(widest) = shrinkable.max_by_key(|&p| widths[p]) else {
            break;
        };
        widths[widest] -= 1;
        total -= 1;
    }
    if let Some(last) = (0..shown.len()).rev().find(|&p| flexible(p)) {
        widths[last] += available.saturating_sub(total);
    }
    shown.into_iter().zip(widths).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::agent::Agent;
    use crate::domain::metadata::pr::PullRequest;
    use crate::domain::metadata::tokens::Totals;
    use crate::test_utils::{at, edit, edit_done, named};

    #[test]
    fn draw_underlines_the_picked_cell_and_targets_filled_link_cells() {
        let agent = [named("a", "a", vec![edit(), edit_done()])];
        let ui = Ui {
            selected: Some("a".into()),
            cell: Cell::Ticket,
            ..Ui::default()
        };
        let rows = ui.rows(&agent, at("10:00:30"));
        let mut buf = Buffer::empty(Rect::new(0, 0, 80, 2));
        let mut hits = Hits::default();
        draw(&rows, &ui, buf.area, &mut buf, &mut hits);
        let line: String = (0..80).map(|x| buf[(x, 1)].symbol()).collect();
        let x = line.find("ABC-123").unwrap() as u16;
        let modifier = |x| buf[(x, 1)].modifier;

        assert_eq!(modifier(2), Modifier::REVERSED | Modifier::BOLD);
        assert_eq!(modifier(x), Modifier::BOLD | Modifier::UNDERLINED);
        assert_eq!(
            hits.targets,
            [
                (Rect::new(0, 1, 80, 1), Target::Agent("a".into())),
                (
                    Rect::new(x, 1, 7, 1),
                    Target::Cell("a".into(), Cell::Ticket)
                )
            ]
        );
    }

    #[test]
    fn draw_hides_optional_columns_whose_cells_are_all_empty() {
        let header = |agent: Agent| {
            let ui = Ui::default();
            let agents = [agent];
            let rows = ui.rows(&agents, at("10:00:30"));
            let mut buf = Buffer::empty(Rect::new(0, 0, 140, 2));
            draw(&rows, &ui, buf.area, &mut buf, &mut Hits::default());
            let line: String = (0..140).map(|x| buf[(x, 0)].symbol()).collect();
            line.split("  ")
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join("|")
        };
        let url = "https://github.com/acme/app/pull/7".to_owned();
        let full = Agent {
            pull_request: Some(PullRequest { number: 7, url }),
            tokens: Some(Totals {
                context: 1200,
                output: 80,
            }),
            ..named("a", "a", vec![edit(), edit_done()])
        };
        let plain = Agent {
            branch: None,
            folder: None,
            pull_request: None,
            tokens: None,
            ..full.clone()
        };

        assert_eq!(
            header(full),
            "Agent|Room ▼|Ticket|PR|Model|Context|Output|Last action|Age|Status"
        );
        assert_eq!(header(plain), "Agent|Room ▼|Model|Last action|Age|Status");
    }

    #[test]
    fn layout_drops_by_rank_then_shrinks_the_widest_flexible_column() {
        let natural = [16, 8, 7, 5, 10, 4, 4, 20, 3, 8];
        let layout = |available| super::layout((0..natural.len()).collect(), &natural, available);

        assert_eq!(
            layout(110),
            [
                (0, 16),
                (1, 8),
                (2, 7),
                (3, 5),
                (4, 10),
                (5, 4),
                (6, 4),
                (7, 27),
                (8, 3),
                (9, 8)
            ]
        );
        assert_eq!(
            layout(67),
            [(0, 12), (1, 8), (2, 7), (3, 5), (7, 12), (8, 3), (9, 8)]
        );
        assert_eq!(layout(20), [(0, 9), (7, 9)]);
        assert_eq!(layout(8), [(0, 4), (7, 4)]);
    }
}
