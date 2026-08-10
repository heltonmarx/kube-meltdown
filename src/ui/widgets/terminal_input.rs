use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, Borders, Paragraph};

/// Renders the simulated terminal input bar.
pub fn render(frame: &mut ratatui::Frame<'_>, area: Rect, input: &str) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title("kubectl")
        .title_alignment(Alignment::Left)
        .border_type(ratatui::widgets::BorderType::Rounded);

    let text = format!("$ {input}_");
    let paragraph = Paragraph::new(text).block(block).style(
        Style::default()
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
    );

    frame.render_widget(paragraph, area);
}
