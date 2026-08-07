use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::Frame;

use crate::app::App;

use super::terminal_input;

/// Renders the base area (status bar + input) stacked vertically.
pub fn render(frame: &mut Frame<'_>, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Ratio(1, 2), Constraint::Ratio(1, 2)])
        .split(area);

    super::status_bar::render(
        frame,
        chunks[0],
        app.score.effective_total(),
        app.score.mean_mttr(),
        app.elapsed_seconds,
        app.remaining_sla_seconds,
    );

    terminal_input::render(frame, chunks[1], &app.input);
}
