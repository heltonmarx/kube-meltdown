use serde::{Deserialize, Serialize};

/// State of an incident within the game loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum IncidentState {
    /// Not yet triggered; waiting for its trigger time to arrive.
    #[default]
    AwaitingTrigger,
    Active,
    Resolved,
}

/// The class of infrastructure problem an incident represents.
///
/// The executor maps each kind to the commands that resolve it. Adding a new
/// type of incident only requires a new variant here and its handlers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IncidentKind {
    /// A pod is in CrashLoopBackOff (e.g. OOMKilled).
    CrashLoop,
    /// A node is under memory pressure.
    NodeMemoryPressure,
    /// A PVC is stuck in Pending.
    StuckPvc,
    /// An HPA won't scale despite high CPU.
    HpaStuck,
    /// A deployment is stalled on a failing readiness probe.
    DeployReadiness,
}

/// Definition of a scenario/incident, serializable from a `scenarios/*.json` file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Incident {
    pub id: String,
    /// Simple identifier like `"web"` or `"node-a"` used to locate the target.
    pub target: String,
    pub description: String,
    /// The kind of problem, determining how it affects the cluster and how to resolve it.
    pub kind: IncidentKind,
    /// Game seconds until the incident triggers. Overridden by the scheduler at
    /// shift build time, so it's optional in the scenario JSON.
    #[serde(default)]
    pub trigger_after_seconds: u64,
    /// SLA in seconds for resolving the incident.
    pub sla_seconds: u64,
    /// Hint shown progressively on repeated `describe`.
    pub hint: String,
    /// Whether this incident is a tutorial (guided) incident.
    #[serde(default)]
    pub tutorial: bool,
    /// Runtime state, not serialized from disk.
    #[serde(skip)]
    pub state: IncidentState,
}

impl Incident {
    /// Produces an `id:`-tagged summary line used in the alerts panel.
    pub fn alert_line(&self) -> String {
        format!("[{}] {}", self.id, self.description)
    }
}
