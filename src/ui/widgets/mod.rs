pub mod alerts_panel;
pub mod logs_panel;
pub mod node_gauges;
pub mod pods_table;
pub mod status_bar;
pub mod status_input;
pub mod summary;
pub mod terminal_input;

use ratatui::Frame;

use crate::app::{App, GameState};

/// Single render function: delegates to each panel.
///
/// No game logic happens here (only state reads).
pub fn render(frame: &mut Frame<'_>, app: &App) {
    if app.game_state == GameState::Finished {
        if let Some(summary) = &app.summary {
            summary::render(frame, frame.area(), summary);
        }
        return;
    }

    let area = frame.area();
    let (pods_area, gauges_area, logs_area, base_area, alerts_area) =
        crate::ui::layout::split(area);

    pods_table::render(frame, pods_area, &app.cluster);
    node_gauges::render(frame, gauges_area, &app.cluster);
    logs_panel::render(frame, logs_area, &app.log_lines);
    status_input::render(frame, base_area, app);
    alerts_panel::render(frame, alerts_area, app.active_alert.as_deref());
}
