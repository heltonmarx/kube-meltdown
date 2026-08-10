use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, Borders, Gauge};

use crate::cluster::node::NodeConditionType;
use crate::cluster::ClusterState;

/// Renders a CPU gauge for each node, one per line.
///
/// Kept simple: each line shows the node name and a CPU `Gauge`, colored by the
/// node's condition (semantic K8s colors).
pub fn render(frame: &mut ratatui::Frame<'_>, area: Rect, state: &ClusterState) {
    let list = Block::default()
        .borders(Borders::ALL)
        .title("Nodes")
        .title_alignment(Alignment::Left)
        .border_type(ratatui::widgets::BorderType::Rounded);

    let inner = list.inner(area);
    frame.render_widget(list, area);

    if state.nodes.is_empty() {
        return;
    }

    let chunks = vertical_chunks(inner, state.nodes.len());
    for (idx, node) in state.nodes.iter().enumerate() {
        if let Some(chunk) = chunks.get(idx) {
            let gauge = Gauge::default()
                .ratio(node.cpu_usage / 100.0)
                .label(format!(
                    "{}  CPU {:.0}% MEM {:.0}% [{}]",
                    node.name,
                    node.cpu_usage,
                    node.mem_usage,
                    node.condition.as_str()
                ))
                .style(Style::default().fg(condition_color(node.condition)));
            frame.render_widget(gauge, *chunk);
        }
    }
}

fn vertical_chunks(area: Rect, count: usize) -> Vec<Rect> {
    Layout::default()
        .direction(Direction::Vertical)
        .constraints(std::iter::repeat_n(
            Constraint::Ratio(1, count as u32),
            count,
        ))
        .split(area)
        .to_vec()
}

/// Semantic color for a node condition: green (healthy), yellow (degraded), red (broken).
fn condition_color(condition: NodeConditionType) -> Color {
    match condition {
        NodeConditionType::Ready => Color::Green,
        NodeConditionType::MemoryPressure => Color::Red,
        NodeConditionType::DiskPressure => Color::Yellow,
    }
}
