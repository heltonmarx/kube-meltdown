pub mod deployment;
pub mod hpa;
pub mod node;
pub mod pod;
pub mod pvc;

pub use deployment::Deployment;
pub use hpa::Hpa;
pub use node::Node;
pub use pod::{Pod, PodStatus};
pub use pvc::Pvc;
use pvc::PvcStatus;

/// Aggregates all state of the simulated cluster.
#[derive(Debug, Clone)]
pub struct ClusterState {
    pub pods: Vec<Pod>,
    pub nodes: Vec<Node>,
    pub deployments: Vec<Deployment>,
    pub hpas: Vec<Hpa>,
    pub pvcs: Vec<Pvc>,
}

/// Extracts the owning deployment name from a pod name (e.g. `web-7d9f...` -> `web`).
pub fn deployment_prefix(pod_name: &str) -> &str {
    pod_name.split('-').next().unwrap_or("")
}

impl ClusterState {
    /// Creates an initial "healthy" cluster used at the start of the game.
    ///
    /// No active incident: all pods Running, everything Ready.
    pub fn seed_default() -> Self {
        let nodes = vec![
            Node::healthy("node-a"),
            Node::healthy("node-b"),
            Node::healthy("node-c"),
        ];

        let pods = vec![
            Pod::healthy("web-7d9f8c5b4-abcde", "node-a"),
            Pod::healthy("web-7d9f8c5b4-fghij", "node-b"),
            Pod::healthy("web-7d9f8c5b4-klmno", "node-c"),
            Pod::healthy("api-6b4d99d5-pqrst", "node-a"),
            Pod::healthy("worker-85488f7c8-x2y3z", "node-b"),
        ];

        let deployments = vec![Deployment::healthy("web")];

        let hpas = vec![Hpa::healthy("web")];

        let pvcs = vec![Pvc {
            name: "data-db".to_string(),
            status: PvcStatus::Bound,
        }];

        Self {
            pods,
            nodes,
            deployments,
            hpas,
            pvcs,
        }
    }

    /// Finds a pod by exact name.
    pub fn find_pod(&self, name: &str) -> Option<&Pod> {
        self.pods.iter().find(|p| p.name == name)
    }

    /// Mutable lookup of a pod by exact name.
    /// (Used in tests and future phases; no direct UI call yet.)
    #[allow(dead_code)]
    pub fn find_pod_mut(&mut self, name: &str) -> Option<&mut Pod> {
        self.pods.iter_mut().find(|p| p.name == name)
    }

    /// Finds the first pod in the cluster that isn't Running.
    ///
    /// Used by the UI/incidents to know whether an active incident exists.
    #[allow(dead_code)]
    pub fn broken_pod(&self) -> Option<&Pod> {
        self.pods
            .iter()
            .find(|p| p.status != PodStatus::Running)
    }

    /// Finds a deployment by exact name.
    pub fn find_deployment_mut(&mut self, name: &str) -> Option<&mut Deployment> {
        self.deployments.iter_mut().find(|d| d.name == name)
    }

    /// Finds a deployment by exact name (immutable).
    pub fn find_deployment(&self, name: &str) -> Option<&Deployment> {
        self.deployments.iter().find(|d| d.name == name)
    }

    /// Finds an HPA by exact name.
    pub fn find_hpa_mut(&mut self, name: &str) -> Option<&mut Hpa> {
        self.hpas.iter_mut().find(|h| h.name == name)
    }

    /// Finds an HPA by exact name (immutable).
    pub fn find_hpa(&self, name: &str) -> Option<&Hpa> {
        self.hpas.iter().find(|h| h.name == name)
    }

    /// Finds a node by exact name.
    pub fn find_node_mut(&mut self, name: &str) -> Option<&mut Node> {
        self.nodes.iter_mut().find(|n| n.name == name)
    }

    /// Finds a node by exact name (immutable).
    pub fn find_node(&self, name: &str) -> Option<&Node> {
        self.nodes.iter().find(|n| n.name == name)
    }

    /// Finds a PVC by exact name.
    pub fn find_pvc_mut(&mut self, name: &str) -> Option<&mut Pvc> {
        self.pvcs.iter_mut().find(|p| p.name == name)
    }

    /// Finds a PVC by exact name (immutable).
    pub fn find_pvc(&self, name: &str) -> Option<&Pvc> {
        self.pvcs.iter().find(|p| p.name == name)
    }

    /// Counts how many pods are Running (to resolve incidents).
    /// (Used by tests and as a general health helper; kept public for future phases.)
    #[allow(dead_code)]
    pub fn healthy_pod_count(&self) -> usize {
        self.pods
            .iter()
            .filter(|p| p.status == PodStatus::Running)
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_default_has_healthy_cluster() {
        let state = ClusterState::seed_default();
        assert_eq!(state.pods.len(), 5);
        assert_eq!(state.nodes.len(), 3);
        assert_eq!(state.healthy_pod_count(), 5);
        assert!(state.broken_pod().is_none());
    }

    #[test]
    fn find_pod_by_name() {
        let state = ClusterState::seed_default();
        assert!(state.find_pod("api-6b4d99d5-pqrst").is_some());
        assert!(state.find_pod("nao-existe").is_none());
    }

    #[test]
    fn rollout_restart_restores_replicas() {
        let mut state = ClusterState::seed_default();
        let deployment = state.find_deployment_mut("web").unwrap();
        deployment.mark_pod_unready();
        assert_eq!(deployment.replicas_ready, 2);
        deployment.rollout_restart();
        assert_eq!(deployment.replicas_ready, 3);
    }
}
