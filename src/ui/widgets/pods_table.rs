use ratatui::layout::{Alignment, Constraint, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, Borders, Row, Table, TableState};

use crate::cluster::ClusterState;
use crate::cluster::pod::PodStatus;

/// Renders the pods table at the top of the screen.
pub fn render(frame: &mut ratatui::Frame<'_>, area: Rect, state: &ClusterState) {
    let header = Row::new(vec![
        "NAME",
        "STATUS",
        "RESTARTS",
        "NODE",
    ]);

    let rows: Vec<Row> = state
        .pods
        .iter()
        .map(|pod| {
            Row::new(vec![
                pod.name.clone(),
                pod.status.as_str().to_string(),
                pod.restarts.to_string(),
                pod.node.clone(),
            ])
            .style(Style::default().fg(status_color(pod.status)))
        })
        .collect();

    let widths = [
        Constraint::Percentage(40),
        Constraint::Percentage(25),
        Constraint::Percentage(12),
        Constraint::Percentage(23),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Pods")
                .title_alignment(Alignment::Left)
                .border_type(ratatui::widgets::BorderType::Rounded),
        )
        .row_highlight_style(Style::default().add_modifier(Modifier::REVERSED));

    let mut table_state = TableState::default();
    table_state.select(None);
    frame.render_stateful_widget(table, area, &mut table_state);
}

/// Semantic K8s status color: green = healthy, yellow = pending, red = broken.
fn status_color(status: PodStatus) -> Color {
    match status {
        PodStatus::Running => Color::Green,
        PodStatus::Pending => Color::Yellow,
        PodStatus::CrashLoopBackOff | PodStatus::Failed => Color::Red,
        PodStatus::Completed => Color::Cyan,
    }
}
