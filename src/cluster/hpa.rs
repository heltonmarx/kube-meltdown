/// State of a HorizontalPodAutoscaler in the simulated cluster.
#[derive(Debug, Clone)]
pub struct Hpa {
    pub name: String,
    pub min_replicas: u32,
    pub max_replicas: u32,
    pub current_replicas: u32,
    pub target_cpu: f64,
    pub current_cpu: f64,
}

impl Hpa {
    pub fn healthy(name: &str) -> Self {
        Self {
            name: name.to_string(),
            min_replicas: 1,
            max_replicas: 10,
            current_replicas: 3,
            target_cpu: 70.0,
            current_cpu: 40.0,
        }
    }

    /// Puts the HPA in a "stuck" state: high CPU but replicas won't scale.
    pub fn set_stuck(&mut self) {
        self.current_cpu = 95.0;
        self.current_replicas = 3;
    }

    /// Simulates manually scaling the deployment, unblocking the HPA.
    pub fn resolve(&mut self) {
        self.current_cpu = 45.0;
        self.current_replicas = 6;
    }
}
