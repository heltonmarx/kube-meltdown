use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::Text;
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};

/// Renders the side alerts panel (Slack-style).
pub fn render(frame: &mut ratatui::Frame<'_>, area: Rect, alert: Option<&str>) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title("Alerts")
        .title_alignment(Alignment::Left)
        .border_type(ratatui::widgets::BorderType::Rounded);

    let text = match alert {
        Some(message) => Text::styled(
            format!("#incidents\n{message}"),
            Style::default().fg(Color::Red),
        ),
        None => Text::styled(
            "#incidents\nNo active incident",
            Style::default().fg(Color::Green),
        ),
    };

    let paragraph = Paragraph::new(text)
        .block(block)
        .wrap(Wrap { trim: true });

    frame.render_widget(paragraph, area);
}
