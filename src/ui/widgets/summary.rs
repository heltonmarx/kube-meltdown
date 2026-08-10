use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph};

use crate::game::ShiftSummary;

/// Renders the final on-call shift summary screen.
pub fn render(frame: &mut ratatui::Frame<'_>, area: Rect, summary: &ShiftSummary) {
    let lines = vec![
        Line::from(vec![Span::styled(
            "KUBE-MELTDOWN — SHIFT SUMMARY",
            Style::default().add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
        Line::from(format!("Incidents total:    {}", summary.incidents_total)),
        Line::from(format!(
            "Incidents resolved: {}",
            summary.incidents_resolved
        )),
        Line::from(format!(
            "Average MTTR:       {}s",
            summary.mean_mttr_seconds
        )),
        Line::from(format!("Final score:        {}", summary.final_score)),
        Line::from(format!("Shift time:         {}s", summary.elapsed_seconds)),
        Line::from(""),
        Line::from("Press any key to exit."),
    ];

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title("Shift Complete")
        .title_alignment(Alignment::Center);

    let paragraph = Paragraph::new(lines)
        .block(block)
        .style(Style::default().fg(Color::Green))
        .alignment(Alignment::Center);

    frame.render_widget(paragraph, area);
}
