/// Represents a stuck PersistentVolumeClaim in the simulated cluster.
///
/// PVCs are only used in incidents of future phases (Phase 7); in Phase 4 the
/// cluster already loads a `Bound` PVC in the initial state.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct Pvc {
    pub name: String,
    pub status: PvcStatus,
}

/// State of a PVC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PvcStatus {
    Bound,
    /// `Pending` only occurs in volume incidents (Phase 7).
    #[allow(dead_code)]
    Pending,
}

impl PvcStatus {
    /// (PVC display will come together with Volume incidents in Phase 7.)
    #[allow(dead_code)]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Bound => "Bound",
            Self::Pending => "Pending",
        }
    }
}

impl Pvc {
    /// Puts this PVC into a stuck `Pending` state (Phase 7 incident).
    pub fn set_pending(&mut self) {
        self.status = PvcStatus::Pending;
    }

    /// Resolves the PVC back to `Bound`.
    pub fn resolve(&mut self) {
        self.status = PvcStatus::Bound;
    }
}

