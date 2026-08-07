/// Penalty applied for incorrect destructive commands in production.
const DESTRUCTIVE_PENALTY: i64 = 25;

/// Base points earned for resolving an incident within SLA.
const RESOLVE_BASE_SCORE: i64 = 100;

/// Scoring system of the on-call shift.
#[derive(Debug, Clone)]
pub struct Score {
    pub total: i64,
    pub incidents_resolved: u32,
    pub mttr_accumulated_seconds: u64,
}

impl Score {
    pub fn new() -> Self {
        Self {
            total: 0,
            incidents_resolved: 0,
            mttr_accumulated_seconds: 0,
        }
    }

    /// Records an incident resolution, computing the MTTR and the score.
    pub fn record_resolution(&mut self, elapsed_seconds_since_trigger: u64, sla_seconds: u64) {
        self.incidents_resolved += 1;
        self.mttr_accumulated_seconds += elapsed_seconds_since_trigger;
        if elapsed_seconds_since_trigger <= sla_seconds {
            self.total += RESOLVE_BASE_SCORE;
        } else if elapsed_seconds_since_trigger <= sla_seconds * 2 {
            self.total += RESOLVE_BASE_SCORE / 2;
        } else {
            self.total += RESOLVE_BASE_SCORE / 4;
        }
    }

    /// Applies the penalty for an incorrect destructive command.
    pub fn apply_destructive_penalty(&mut self) {
        self.total -= DESTRUCTIVE_PENALTY;
    }

    /// Average MTTR in seconds (0 if nothing resolved yet).
    pub fn mean_mttr(&self) -> u64 {
        if self.incidents_resolved == 0 {
            0
        } else {
            self.mttr_accumulated_seconds / u64::from(self.incidents_resolved)
        }
    }

    /// Clamps: prevents a negative total.
    pub fn effective_total(&self) -> i64 {
        self.total.max(0)
    }
}

impl Default for Score {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolution_within_sla_rewards_full_score() {
        let mut score = Score::new();
        score.record_resolution(10, 60);
        assert_eq!(score.total, 100);
        assert_eq!(score.incidents_resolved, 1);
        assert_eq!(score.mean_mttr(), 10);
    }

    #[test]
    fn destructive_penalty_reduces_score() {
        let mut score = Score::new();
        score.total = 200;
        score.apply_destructive_penalty();
        assert_eq!(score.total, 175);
    }

    #[test]
    fn effective_total_is_non_negative() {
        let mut score = Score::new();
        score.total = -50;
        assert_eq!(score.effective_total(), 0);
    }
}
