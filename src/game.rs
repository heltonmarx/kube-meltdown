/// How long a shift runs, in game seconds.
pub const SHIFT_SECONDS: u64 = 180;

/// Seconds (in game time) until the first incident triggers.
pub const FIRST_TRIGGER_SECONDS: u64 = 10;

/// Multiplier applied to the gap between consecutive incidents each time,
/// producing increasingly frequent incidents as the shift progresses.
pub const GAP_DECAY: f64 = 0.6;

/// Where scenario JSON files are loaded from.
pub const SCENARIOS_DIR: &str = "scenarios";

/// Snapshot of a finished shift, shown on the summary screen.
#[derive(Debug, Clone, Default)]
pub struct ShiftSummary {
    pub incidents_total: usize,
    pub incidents_resolved: usize,
    pub mean_mttr_seconds: u64,
    pub final_score: i64,
    pub elapsed_seconds: u64,
}
