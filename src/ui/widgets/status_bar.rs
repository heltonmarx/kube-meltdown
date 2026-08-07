use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, Borders, Paragraph};

/// Renders the status bar at the bottom, with score, MTTR, elapsed time
/// and the active incident's remaining SLA budget.
pub fn render(
    frame: &mut ratatui::Frame<'_>,
    area: Rect,
    score: i64,
    mttr: u64,
    elapsed: u64,
    remaining_sla: Option<u64>,
) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title("Status")
        .title_alignment(Alignment::Left)
        .border_type(ratatui::widgets::BorderType::Rounded);

    let sla = match remaining_sla {
        Some(seconds) => format!("[{seconds}s]"),
        None => "[-]".to_string(),
    };
    let text = format!(
        "Score: {score}   |   Avg MTTR: {mttr}s   |   Shift: {elapsed}s   |   SLA: {sla}   |   [q] quit"
    );
    let paragraph = Paragraph::new(text)
        .block(block)
        .style(Style::default().fg(Color::Cyan));

    frame.render_widget(paragraph, area);
}
