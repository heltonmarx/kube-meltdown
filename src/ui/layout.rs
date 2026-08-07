use ratatui::layout::{Constraint, Direction, Layout, Rect};

/// Layout panels: pods, gauges, logs, input, alerts — in this order.
pub type SplitResult = (Rect, Rect, Rect, Rect, Rect);

/// Defines the spatial split of the interface panels.
///
/// Left column (75%): pods table, node gauges, logs, input.
/// Right column (25%): alerts panel.
pub fn split(area: Rect) -> SplitResult {
    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(75), Constraint::Percentage(25)])
        .split(area);

    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Percentage(20),
            Constraint::Percentage(45),
            Constraint::Percentage(10),
        ])
        .split(horizontal[0]);

    (
        vertical[0],
        vertical[1],
        vertical[2],
        vertical[3],
        horizontal[1],
    )
}
