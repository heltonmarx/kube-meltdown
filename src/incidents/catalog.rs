use std::fs;
use std::path::Path;

use super::scenario::Incident;

/// Loads the incident catalog from every `*.json` scenario file in `dir`.
///
/// Returns an empty catalog if the directory is missing or unreadable, so the
/// game degrades gracefully.
pub fn load_catalog(dir: &Path) -> Vec<Incident> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return Vec::new(),
    };

    let mut catalog = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().map_or(true, |e| e != "json") {
            continue;
        }
        if let Some(incident) = load_file(&path) {
            catalog.push(incident);
        }
    }
    catalog
}

fn load_file(path: &Path) -> Option<Incident> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::incidents::scenario::{IncidentKind, IncidentState};

    fn sample(id: &str) -> Incident {
        Incident {
            id: id.to_string(),
            target: "web".to_string(),
            description: "sample".to_string(),
            kind: IncidentKind::CrashLoop,
            trigger_after_seconds: 5,
            sla_seconds: 60,
            hint: "hint".to_string(),
            tutorial: false,
            state: IncidentState::AwaitingTrigger,
        }
    }

    #[test]
    fn sample_is_loadable_roundtrip() {
        let incident = sample("a");
        let json = serde_json::to_string(&incident).unwrap();
        let back: Incident = serde_json::from_str(&json).unwrap();
        assert_eq!(back.id, "a");
        assert_eq!(back.state, IncidentState::AwaitingTrigger);
    }
}
