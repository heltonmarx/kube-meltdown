/// Represents a Deployment in the simulated cluster.
#[derive(Debug, Clone)]
pub struct Deployment {
    pub name: String,
    pub replicas_desired: u32,
    pub replicas_ready: u32,
}

impl Deployment {
    pub fn healthy(name: &str) -> Self {
        Self {
            name: name.to_string(),
            replicas_desired: 3,
            replicas_ready: 3,
        }
    }

    /// Decrements the count of replicas pointing to a healthy pod.
    ///
    /// Does it only adjust the ready counter? No: here we just mark a
    /// replica as "lost" when a pod linked to it crashes.
    pub fn mark_pod_unready(&mut self) {
        self.replicas_ready = self.replicas_ready.saturating_sub(1);
    }

    /// Restarts the rollout (via `rollout restart`), restoring the replicas.
    pub fn rollout_restart(&mut self) {
        self.replicas_ready = self.replicas_desired;
    }

    /// Simulates a readiness probe failure stalling the rollout: ready < desired.
    pub fn stall_on_readiness(&mut self) {
        self.replicas_ready = self.replicas_ready.saturating_sub(1);
    }

    /// Applies the `edit deployment` patch that fixes the readiness probe.
    pub fn fix_readiness(&mut self) {
        self.replicas_ready = self.replicas_desired;
    }
}
