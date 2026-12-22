//! The agent table: which columns fit, how wide each is, and which rows show.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

use crate::text;
use crate::ui::column::Column;
use crate::ui::input::Hits;
use crate::ui::rows::Row;
use crate::ui::state::Ui;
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
/// keep the selection in view. The header is underlined, and a selected row
/// is reversed and bold, without its cells' own styles except the attention reason.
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
    let width = usize::from(area.width);
    let mut x = 2;
    let mut placed = Vec::new();
    for (i, w) in layout(&natural, width.saturating_sub(2)) {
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
    let shown = rows.iter().zip(&cells).enumerate().skip(first);
    for ((i, (row, cells)), y) in shown.take(visible).zip(area.y + 1..) {
        hits.targets.push((line(y), row.agent.id.clone()));
        if Some(i) == selected {
            buf.set_style(line(y), reversed);
        }
        if row.presence.attention().is_some() && area.width > 0 {
            buf.set_string(area.x, y, "!", ui.palette.style(Tone::Attention));
        }
        for &(column, x, w) in &placed {
            let (text, tone) = &cells[column];
            let style = match (Some(i) == selected, tone) {
                (true, Tone::Attention) => ui.palette.style(*tone).add_modifier(Modifier::REVERSED),
                (true, _) => reversed.add_modifier(Modifier::BOLD),
                (false, _) => ui.palette.style(*tone),
            };
            buf.set_style(Rect::new(x, y, w as u16, 1), style);
            buf.set_string(x, y, text::fit(text, w), style);
        }
    }
}

/// Each shown column's index and width, from the columns' natural widths.
///
/// While even their floors don't fit in `available`, the column with the
/// highest drop rank drops. Then the Agent and Last action columns shrink,
/// widest first, and Last action takes any spare width.
fn layout(natural: &[usize], available: usize) -> Vec<(usize, usize)> {
    let rank = |i: usize| Column::ALL[i].spec().2;
    let floor = |i: usize| match rank(i) {
        None => natural[i].min(MIN_FLEXIBLE),
        Some(_) => natural[i],
    };
    let gaps = |n: usize| GAP * n.saturating_sub(1);
    let mut shown: Vec<usize> = (0..natural.len()).collect();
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
    #[test]
    fn layout_drops_by_rank_then_shrinks_the_widest_flexible_column() {
        let natural = [16, 8, 10, 20, 3, 8];
        let layout = |available| super::layout(&natural, available);

        assert_eq!(
            layout(90),
            [(0, 16), (1, 8), (2, 10), (3, 35), (4, 3), (5, 8)]
        );
        assert_eq!(layout(58), [(0, 16), (1, 8), (3, 15), (4, 3), (5, 8)]);
        assert_eq!(layout(20), [(0, 9), (3, 9)]);
        assert_eq!(layout(8), [(0, 4), (3, 4)]);
    }
}
