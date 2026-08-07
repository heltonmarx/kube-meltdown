/// Represents the state of a Pod in the simulated cluster.
///
/// `Pending`, `Completed` and `Failed` aren't triggered yet in Phase 4, but
/// they are part of the domain model required in Phase 1 (and future incidents).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum PodStatus {
    Running,
    Pending,
    CrashLoopBackOff,
    Completed,
    Failed,
}

impl PodStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Running => "Running",
            Self::Pending => "Pending",
            Self::CrashLoopBackOff => "CrashLoopBackOff",
            Self::Completed => "Completed",
            Self::Failed => "Failed",
        }
    }
}

/// Represents the simulated root cause of a problematic pod.
///
/// Not every pod needs a root cause; only pods with an incident.
/// We use `Option<RootCause>` outside this struct to keep the type simple.
/// `ImagePullError` and `ReadinessProbeFailed` are used by incidents in future phases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum RootCause {
    OomKilled,
    ImagePullError,
    ReadinessProbeFailed,
}

impl RootCause {
    pub fn describe(&self) -> &'static str {
        match self {
            Self::OomKilled => "container killed due to memory pressure (OOMKilled)",
            Self::ImagePullError => "failed to pull the image (ErrImagePull)",
            Self::ReadinessProbeFailed => "readiness probe failing (no ready endpoints)",
        }
    }
}

/// A Pod within the cluster.
///
/// The `image`, `cpu` and `mem` fields are part of the Phase 1 model; they aren't
/// read by the UI in Phase 4 yet, but will be used in gauges/future incidents.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct Pod {
    pub name: String,
    pub status: PodStatus,
    pub restarts: u32,
    pub node: String,
    pub image: String,
    pub cpu: f64,
    pub mem: u64,
    pub root_cause: Option<RootCause>,
}

impl Pod {
    pub fn healthy(name: &str, node: &str) -> Self {
        Self {
            name: name.to_string(),
            status: PodStatus::Running,
            restarts: 0,
            node: node.to_string(),
            image: "nginx:1.25".to_string(),
            cpu: 0.1,
            mem: 64,
            root_cause: None,
        }
    }
}
