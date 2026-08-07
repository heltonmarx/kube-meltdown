use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};

/// Renders the command output logs panel, pinned to the newest lines.
pub fn render(frame: &mut ratatui::Frame<'_>, area: Rect, lines: &[String]) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title("Command Output")
        .title_alignment(Alignment::Left)
        .border_type(ratatui::widgets::BorderType::Rounded);

    let inner_height = block.inner(area).height.saturating_sub(1) as usize;
    // Show the most recent `inner_height` lines so new output is always visible.
    let visible: Vec<String> = if lines.len() > inner_height {
        lines[lines.len() - inner_height..].to_vec()
    } else {
        lines.to_vec()
    };

    let paragraph = Paragraph::new(visible.join("\n"))
        .block(block)
        .style(Style::default().fg(Color::White))
        .wrap(Wrap { trim: true });

    frame.render_widget(paragraph, area);
}
