use crate::cluster::deployment_prefix;
use crate::cluster::{
    node::NodeConditionType, pod::PodStatus, pod::RootCause, pvc::PvcStatus, ClusterState,
};

use super::scenario::Incident;

/// Applies an incident's effect to the cluster when it becomes active.
///
/// Mutates the target object so the player can observe and repair it.
pub fn apply_effect(incident: &Incident, state: &mut ClusterState) {
    match incident.kind {
        super::scenario::IncidentKind::CrashLoop => {
            if let Some(pod) = state.find_pod_mut(&incident.target) {
                pod.status = PodStatus::CrashLoopBackOff;
                pod.restarts = 12;
                pod.root_cause = Some(RootCause::OomKilled);
            }
            // Mark the owning deployment replica as unready.
            if let Some(deployment) = state.find_deployment_mut(deployment_prefix(&incident.target))
            {
                deployment.mark_pod_unready();
            }
        }
        super::scenario::IncidentKind::NodeMemoryPressure => {
            if let Some(node) = state.find_node_mut(&incident.target) {
                node.apply_memory_pressure();
            }
        }
        super::scenario::IncidentKind::StuckPvc => {
            if let Some(pvc) = state.find_pvc_mut(&incident.target) {
                pvc.set_pending();
            }
        }
        super::scenario::IncidentKind::HpaStuck => {
            if let Some(hpa) = state.find_hpa_mut(&incident.target) {
                hpa.set_stuck();
            }
        }
        super::scenario::IncidentKind::DeployReadiness => {
            if let Some(deployment) = state.find_deployment_mut(&incident.target) {
                deployment.stall_on_readiness();
            }
        }
    }
}

/// Returns `true` when the incident's underlying problem is gone from the cluster.
///
/// The executor applies command effects to the cluster; the app calls this after
/// each command to decide whether the active incident is resolved.
pub fn is_resolved(incident: &Incident, state: &ClusterState) -> bool {
    match incident.kind {
        super::scenario::IncidentKind::CrashLoop => state
            .find_pod(&incident.target)
            .is_none_or(|p| p.status == PodStatus::Running),
        super::scenario::IncidentKind::NodeMemoryPressure => state
            .find_node(&incident.target)
            .map_or(true, |n| n.condition == NodeConditionType::Ready),
        super::scenario::IncidentKind::StuckPvc => state
            .find_pvc(&incident.target)
            .map_or(true, |p| p.status == PvcStatus::Bound),
        super::scenario::IncidentKind::HpaStuck => state
            .find_hpa(&incident.target)
            .map_or(true, |h| h.current_cpu <= h.target_cpu),
        super::scenario::IncidentKind::DeployReadiness => state
            .find_deployment(&incident.target)
            .map_or(true, |d| d.replicas_ready == d.replicas_desired),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::incidents::scenario::{Incident, IncidentKind, IncidentState};

    fn incident(kind: IncidentKind, target: &str) -> Incident {
        Incident {
            id: "i".to_string(),
            target: target.to_string(),
            description: "d".to_string(),
            kind,
            trigger_after_seconds: 0,
            sla_seconds: 60,
            hint: "h".to_string(),
            tutorial: false,
            state: IncidentState::Active,
        }
    }

    #[test]
    fn crashloop_resolves_when_pod_running() {
        let mut state = ClusterState::seed_default();
        let inc = incident(IncidentKind::CrashLoop, "web-7d9f8c5b4-abcde");
        apply_effect(&inc, &mut state);
        assert!(!is_resolved(&inc, &state));
        state.find_pod_mut("web-7d9f8c5b4-abcde").unwrap().status = PodStatus::Running;
        assert!(is_resolved(&inc, &state));
    }

    #[test]
    fn memory_pressure_resolves_when_node_ready() {
        let mut state = ClusterState::seed_default();
        let inc = incident(IncidentKind::NodeMemoryPressure, "node-a");
        apply_effect(&inc, &mut state);
        assert!(!is_resolved(&inc, &state));
        state.find_node_mut("node-a").unwrap().condition = NodeConditionType::Ready;
        assert!(is_resolved(&inc, &state));
    }

    #[test]
    fn stuck_pvc_resolves_when_bound() {
        let mut state = ClusterState::seed_default();
        let inc = incident(IncidentKind::StuckPvc, "data-db");
        apply_effect(&inc, &mut state);
        assert!(!is_resolved(&inc, &state));
        state.find_pvc_mut("data-db").unwrap().status = PvcStatus::Bound;
        assert!(is_resolved(&inc, &state));
    }

    #[test]
    fn hpa_resolves_when_cpu_below_target() {
        let mut state = ClusterState::seed_default();
        let inc = incident(IncidentKind::HpaStuck, "web");
        apply_effect(&inc, &mut state);
        assert!(!is_resolved(&inc, &state));
        state.find_hpa_mut("web").unwrap().resolve();
        assert!(is_resolved(&inc, &state));
    }

    #[test]
    fn readiness_resolves_when_replicas_ready() {
        let mut state = ClusterState::seed_default();
        let inc = incident(IncidentKind::DeployReadiness, "web");
        apply_effect(&inc, &mut state);
        assert!(!is_resolved(&inc, &state));
        state.find_deployment_mut("web").unwrap().fix_readiness();
        assert!(is_resolved(&inc, &state));
    }
}
