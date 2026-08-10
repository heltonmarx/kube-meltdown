use std::collections::VecDeque;

use rand::{Rng, RngExt};

use super::scenario::{Incident, IncidentState};

/// Builds the full sequence of incidents for a shift, spaced with increasing
/// frequency (earlier gaps are larger, later gaps shrink) and chosen at random.
///
/// The shift runs for `shift_seconds`; the first incident triggers at
/// `first_trigger_seconds`; each subsequent incident is scheduled `gap` seconds
/// after the previous one, where `gap` shrinks by `gap_decay`.
pub fn build_shift(
    mut pool: Vec<Incident>,
    rng: &mut impl Rng,
    shift_seconds: u64,
    first_trigger_seconds: u64,
    gap_decay: f64,
) -> VecDeque<Incident> {
    let mut sequence = VecDeque::new();
    let mut trigger = first_trigger_seconds;
    let mut gap = initial_gap(shift_seconds);

    while trigger < shift_seconds {
        if pool.is_empty() {
            break;
        }
        let idx = rng.random_range(0..pool.len());
        let mut incident = pool.remove(idx);
        incident.trigger_after_seconds = trigger;
        incident.state = IncidentState::AwaitingTrigger;
        sequence.push_back(incident);

        trigger = trigger + gap.max(1);
        gap = (gap as f64 * gap_decay).round().max(1.0) as u64;
    }
    sequence
}

/// Activates the first awaiting incident whose trigger time has arrived.
///
/// The game plays one incident at a time, so a single due incident is made
/// `Active`; any others that are due stay queued (`AwaitingTrigger`) and will
/// start on a later call once the current one is resolved.
///
/// Returns the id of the incident that just triggered, if any.
pub fn trigger_due(incidents: &mut VecDeque<Incident>, elapsed_seconds: u64) -> Option<String> {
    incidents.iter_mut().find_map(|incident| {
        (incident.state == IncidentState::AwaitingTrigger
            && elapsed_seconds >= incident.trigger_after_seconds)
            .then(|| {
                incident.state = IncidentState::Active;
                incident.id.clone()
            })
    })
}

/// The first gap between incidents, ~25% of the shift.
fn initial_gap(shift_seconds: u64) -> u64 {
    ((shift_seconds as f64 * 0.25).max(1.0)) as u64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::incidents::scenario::IncidentKind;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn sample(id: &str) -> Incident {
        Incident {
            id: id.to_string(),
            target: "web".to_string(),
            description: "sample".to_string(),
            kind: IncidentKind::CrashLoop,
            trigger_after_seconds: 0,
            sla_seconds: 60,
            hint: "hint".to_string(),
            tutorial: false,
            state: IncidentState::AwaitingTrigger,
        }
    }

    #[test]
    fn sequences_incidents_with_increasing_frequency() {
        let pool = vec![sample("a"), sample("b"), sample("c")];
        let mut rng = StdRng::seed_from_u64(7);
        let seq = build_shift(pool, &mut rng, 180, 10, 0.6);

        assert!(!seq.is_empty());
        let triggers: Vec<u64> = seq.iter().map(|i| i.trigger_after_seconds).collect();
        for w in triggers.windows(2) {
            assert!(w[1] > w[0], "triggers must be strictly increasing");
        }
        assert!(*triggers.last().unwrap() < 180);
    }

    #[test]
    fn empty_pool_yields_empty_sequence() {
        let mut rng = StdRng::seed_from_u64(1);
        let seq = build_shift(Vec::new(), &mut rng, 180, 10, 0.6);
        assert!(seq.is_empty());
    }

    #[test]
    fn awaits_then_triggers_at_time() {
        let mut incidents = VecDeque::from([sample("a"), sample("b")]);
        incidents[0].trigger_after_seconds = 5;
        incidents[1].trigger_after_seconds = 5;
        assert_eq!(trigger_due(&mut incidents, 3), None);
        // Only the first due incident becomes active at a time.
        assert_eq!(trigger_due(&mut incidents, 5), Some("a".to_string()));
        assert_eq!(incidents[0].state, IncidentState::Active);
        assert_eq!(incidents[1].state, IncidentState::AwaitingTrigger);
        // The second starts on a later call once the first is resolved.
        incidents[0].state = IncidentState::Resolved;
        assert_eq!(trigger_due(&mut incidents, 5), Some("b".to_string()));
        assert_eq!(incidents[1].state, IncidentState::Active);
    }
}
