use std::collections::VecDeque;
use std::path::PathBuf;
use std::time::Instant;

use crate::cluster::ClusterState;
use crate::commands::executor::{self, ExecutedResult};
use crate::commands::parser;
use crate::game::{self, ShiftSummary};
use crate::incidents::catalog;
use crate::incidents::resolver;
use crate::incidents::scenario::{Incident, IncidentKind, IncidentState};
use crate::incidents::scheduler;
use crate::score::Score;

/// The overall state of a shift.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameState {
    Playing,
    Finished,
}

/// Global game state.
pub struct App {
    pub cluster: ClusterState,
    pub score: Score,
    /// Incidents scheduled across the shift (awaiting, active and resolved).
    pub incidents: VecDeque<Incident>,
    /// Log lines shown in the central panel.
    pub log_lines: Vec<String>,
    /// String the player is currently typing.
    pub input: String,
    /// Side alert message (None = no active incident).
    pub active_alert: Option<String>,
    /// Seconds left on the active incident's SLA (None = none active).
    pub remaining_sla_seconds: Option<u64>,
    /// Total elapsed game seconds.
    pub elapsed_seconds: u64,
    pub game_state: GameState,
    /// Whether a guided tutorial shift is active.
    pub tutorial: bool,
    /// Populated once the shift ends, for the summary screen.
    pub summary: Option<ShiftSummary>,
    started_at: Instant,
    last_tick: Instant,
    active_id: Option<String>,
    active_started_at: Option<Instant>,
    active_sla: Option<u64>,
    total_incidents: usize,
}

impl App {
    pub fn new(tutorial: bool) -> Self {
        let (cluster, incidents) = if tutorial {
            (ClusterState::seed_default(), tutorial_shift())
        } else {
            let cluster = ClusterState::seed_default();
            let mut rng = rand::rng();
            let pool = catalog::load_catalog(&scenarios_dir());
            let incidents = scheduler::build_shift(
                pool,
                &mut rng,
                game::SHIFT_SECONDS,
                game::FIRST_TRIGGER_SECONDS,
                game::GAP_DECAY,
            );
            (cluster, incidents)
        };
        let total = incidents.len();

        Self {
            cluster,
            score: Score::new(),
            incidents,
            log_lines: vec![String::from(
                "kube-meltdown — shift started. Type 'help' to see commands.",
            )],
            input: String::new(),
            active_alert: None,
            remaining_sla_seconds: None,
            elapsed_seconds: 0,
            game_state: GameState::Playing,
            tutorial,
            summary: None,
            started_at: Instant::now(),
            last_tick: Instant::now(),
            active_id: None,
            active_started_at: None,
            active_sla: None,
            total_incidents: total,
        }
    }

    /// Pushes a line to the log (the logs panel keeps the newest lines visible).
    pub fn push_log(&mut self, text: impl AsRef<str>) {
        self.log_lines.push(text.as_ref().to_string());
    }

    /// Executes the typed string as a command, updating state, log and score.
    pub fn run_command(&mut self) -> Option<bool> {
        let trimmed = self.input.trim().to_string();
        self.input.clear();
        if trimmed.is_empty() {
            return None;
        }
        self.push_log(format!("$ {trimmed}"));

        match parser::parse(&trimmed) {
            Ok(command) => {
                if command == parser::Command::Quit {
                    return Some(true);
                }
                let (output, result) = executor::execute(&mut self.cluster, command);
                match result {
                    ExecutedResult::OkDestructive => {
                        self.score.apply_destructive_penalty();
                        self.push_log(output);
                    }
                    ExecutedResult::Err(msg) => {
                        self.push_log(format!("Error: {msg}"));
                    }
                    ExecutedResult::Ok => {
                        self.push_log(output);
                    }
                }
                self.after_command();
                None
            }
            Err(err) => {
                self.push_log(format!("Error: {err}"));
                None
            }
        }
    }

    /// Checks whether the active incident is now resolved, and if so closes it out.
    fn after_command(&mut self) {
        let resolved = self.active_id.as_deref().and_then(|id| {
            let active = self.incidents.iter().find(|i| i.id == id)?;
            (active.state == IncidentState::Active && resolver::is_resolved(active, &self.cluster))
                .then_some(id.to_string())
        });
        if let Some(id) = resolved {
            self.resolve_active(id);
        }
        self.refresh_alert();
    }

    fn resolve_active(&mut self, id: String) {
        for incident in &mut self.incidents {
            if incident.id == id && incident.state == IncidentState::Active {
                incident.state = IncidentState::Resolved;
            }
        }
        if let (Some(sla), Some(start)) = (self.active_sla, self.active_started_at) {
            let mttr = start.elapsed().as_secs();
            self.score.record_resolution(mttr, sla);
            self.push_log(format!(
                "[incident resolved] MTTR: {mttr}s · SLA: {sla}s · score: {}",
                self.score.effective_total()
            ));
        }
        self.active_id = None;
        self.active_started_at = None;
        self.active_sla = None;
        self.remaining_sla_seconds = None;
    }

    /// Returns the active incident, if any (for the UI).
    pub fn active_incident(&self) -> Option<&Incident> {
        self.incidents
            .iter()
            .find(|i| i.state == IncidentState::Active)
    }

    /// Updates the side alert text and SLA countdown based on the active incident.
    fn refresh_alert(&mut self) {
        match self.active_incident() {
            Some(incident) => {
                self.active_alert = Some(format!(
                    "{}\nHint: {}",
                    incident.alert_line(),
                    incident.hint
                ));
                if let (Some(start), Some(sla)) = (self.active_started_at, self.active_sla) {
                    let used = start.elapsed().as_secs();
                    self.remaining_sla_seconds = Some(sla.saturating_sub(used));
                }
            }
            None => {
                self.active_alert = None;
                self.remaining_sla_seconds = None;
            }
        }
    }

    /// Advances the simulation on 200ms ticks.
    pub fn tick(&mut self) {
        if self.game_state == GameState::Finished {
            return;
        }
        let now = Instant::now();
        if now.duration_since(self.last_tick).as_millis() < 200 {
            return;
        }
        self.last_tick = now;
        self.elapsed_seconds = now.duration_since(self.started_at).as_secs();

        if self.elapsed_seconds >= game::SHIFT_SECONDS {
            self.finish_shift();
            return;
        }

        // Trigger an incident if its time has arrived. Only one incident may be
        // active at a time: if one is still unsolved, later incidents stay queued
        // until it is resolved, otherwise a second Active incident would never be
        // tracked (or resolved) and the game would hang on an invisible alert.
        if self.active_id.is_some() {
            self.refresh_alert();
            return;
        }
        if let Some(id) = scheduler::trigger_due(&mut self.incidents, self.elapsed_seconds) {
            spawn_effect(&mut self.cluster, &self.incidents, &id);
            self.push_log(format!("[ALERT] Incident triggered: {id}"));
            let active = self
                .incidents
                .iter()
                .find(|i| i.id == id.as_str())
                .map(|i| (i.id.clone(), i.sla_seconds, i.hint.clone()));
            if let Some((incident_id, sla, hint)) = active {
                // Tutorial mode surfaces the incident hint automatically to guide play.
                if self.tutorial {
                    self.push_log(format!("[HINT] {hint}"));
                }
                self.active_id = Some(incident_id);
                self.active_started_at = Some(Instant::now());
                self.active_sla = Some(sla);
            }
        }
        self.refresh_alert();
    }

    fn finish_shift(&mut self) {
        self.game_state = GameState::Finished;
        self.summary = Some(ShiftSummary {
            incidents_total: self.total_incidents,
            incidents_resolved: self.score.incidents_resolved as usize,
            mean_mttr_seconds: self.score.mean_mttr(),
            final_score: self.score.effective_total(),
            elapsed_seconds: self.elapsed_seconds,
        });
        self.push_log("[SHIFT OVER] The on-call shift has ended.");
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new(false)
    }
}

/// Applies the effect of an active incident to the cluster.
fn spawn_effect(cluster: &mut ClusterState, incidents: &VecDeque<Incident>, id: &str) {
    if let Some(incident) = incidents.iter().find(|i| i.id == id) {
        resolver::apply_effect(incident, cluster);
    }
}

/// Builds a single guided tutorial shift with the crash-loop incident.
fn tutorial_shift() -> VecDeque<Incident> {
    let mut incident = incident_by_id("crash-loop");
    incident.trigger_after_seconds = 5;
    incident.state = IncidentState::AwaitingTrigger;
    VecDeque::from([incident])
}

fn incident_by_id(id: &str) -> Incident {
    catalog::load_catalog(&scenarios_dir())
        .into_iter()
        .find(|i| i.id == id)
        .unwrap_or_else(|| Incident {
            id: id.to_string(),
            target: String::new(),
            description: String::new(),
            kind: IncidentKind::CrashLoop,
            trigger_after_seconds: 5,
            sla_seconds: 60,
            hint: String::new(),
            tutorial: true,
            state: IncidentState::AwaitingTrigger,
        })
}

fn scenarios_dir() -> PathBuf {
    PathBuf::from(game::SCENARIOS_DIR)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Simulates an incident becoming active, as `tick` would.
    fn activate(app: &mut App) {
        let id = app.incidents[0].id.clone();
        app.incidents[0].state = IncidentState::Active;
        spawn_effect(&mut app.cluster, &app.incidents, &id);
        app.active_id = Some(id.clone());
        app.active_started_at = Some(Instant::now());
        app.active_sla = Some(app.incidents[0].sla_seconds);
        app.refresh_alert();
    }

    #[test]
    fn tutorial_incident_resolves_via_delete_pod() {
        let mut app = App::new(true);
        assert_eq!(app.incidents.len(), 1);
        assert_eq!(app.incidents[0].id, "crash-loop");
        activate(&mut app);
        assert_eq!(app.score.incidents_resolved, 0);

        app.input = String::from("delete pod web-7d9f8c5b4-abcde");
        app.run_command();

        assert_eq!(app.score.incidents_resolved, 1);
        assert!(app.active_incident().is_none());
    }

    #[test]
    fn cannot_resolve_incident_with_irrelevant_command() {
        let mut app = App::new(true);
        activate(&mut app);

        app.input = String::from("get pods");
        app.run_command();

        assert_eq!(app.score.incidents_resolved, 0);
        assert!(app.active_incident().is_some());
    }
}
