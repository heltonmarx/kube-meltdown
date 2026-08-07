/// Health condition of a Node (e.g. `MemoryPressure`, `Ready`).
///
/// `MemoryPressure` and `DiskPressure` are triggered by incidents in future phases
/// (Phase 7); in Phase 4 all nodes start `Ready`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum NodeConditionType {
    Ready,
    MemoryPressure,
    DiskPressure,
}

impl NodeConditionType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Ready => "Ready",
            Self::MemoryPressure => "MemoryPressure",
            Self::DiskPressure => "DiskPressure",
        }
    }
}

/// Represents the state of a Node in the simulated cluster.
#[derive(Debug, Clone)]
pub struct Node {
    pub name: String,
    pub cpu_usage: f64,
    pub mem_usage: f64,
    pub condition: NodeConditionType,
}

impl Node {
    pub fn healthy(name: &str) -> Self {
        Self {
            name: name.to_string(),
            cpu_usage: 25.0,
            mem_usage: 40.0,
            condition: NodeConditionType::Ready,
        }
    }

    /// Applies memory pressure to this node (Phase 7 incident).
    pub fn apply_memory_pressure(&mut self) {
        self.mem_usage = 96.0;
        self.condition = NodeConditionType::MemoryPressure;
    }

    /// Resolves memory pressure, restoring the node to Ready.
    pub fn resolve_memory_pressure(&mut self) {
        self.mem_usage = 55.0;
        self.condition = NodeConditionType::Ready;
    }
}
