use crate::cluster::deployment_prefix;
use crate::cluster::node::NodeConditionType;
use crate::cluster::pod::PodStatus;
use crate::cluster::ClusterState;
use crate::commands::parser::Command;

/// Output type of an executed command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecutedResult {
    /// Command executed successfully — the text goes to the logs panel.
    Ok,
    /// Command executed but considered destructively incorrect (penalty).
    OkDestructive,
    /// Command error — the text goes to the logs panel as a warning.
    Err(String),
}

/// Applies a `Command` to the cluster state and returns the output text.
///
/// All cluster mutation happens here; incident *resolution* (deciding that a
/// problem is gone) is checked afterwards by the app against the cluster state.
pub fn execute(state: &mut ClusterState, command: Command) -> (String, ExecutedResult) {
    match command {
        Command::GetPods => (format_pods(state), ExecutedResult::Ok),
        Command::GetNodes => (format_nodes(state), ExecutedResult::Ok),
        Command::GetHpas => (format_hpas(state), ExecutedResult::Ok),
        Command::GetPvcs => (format_pvcs(state), ExecutedResult::Ok),
        Command::DescribePod(name) => describe_pod(state, &name),
        Command::DescribeNode(name) => describe_node(state, &name),
        Command::DescribeHpa(name) => describe_hpa(state, &name),
        Command::DescribePvc(name) => describe_pvc(state, &name),
        Command::DeletePod(name) => delete_pod(state, &name),
        Command::DeletePvc(name) => delete_pvc(state, &name),
        Command::RolloutRestartDeployment(name) => rollout_restart(state, &name),
        Command::ScaleDeployment { name, replicas } => scale_deployment(state, &name, replicas),
        Command::EditDeployment(name) => edit_deployment(state, &name),
        Command::Help => (help_text(), ExecutedResult::Ok),
        Command::Quit => ("Ending shift...".to_string(), ExecutedResult::Ok),
    }
}

fn format_pods(state: &ClusterState) -> String {
    let mut out =
        String::from("NAME                         READY  STATUS           RESTARTS   NODE");
    for pod in &state.pods {
        let status = pod.status.as_str();
        let ready = if pod.status == PodStatus::Running {
            "1/1"
        } else {
            "0/1"
        };
        out.push_str(&format!(
            "\n{:<28} {:<6} {:<16} {:<9} {}",
            pod.name, ready, status, pod.restarts, pod.node
        ));
    }
    out
}

fn format_nodes(state: &ClusterState) -> String {
    let mut out = String::from("NAME      CPU     MEM     CONDITION");
    for node in &state.nodes {
        out.push_str(&format!(
            "\n{:<10} {:<6.1}% {:<6.1}% {}",
            node.name,
            node.cpu_usage,
            node.mem_usage,
            node.condition.as_str()
        ));
    }
    out
}

fn format_hpas(state: &ClusterState) -> String {
    let mut out = String::from("NAME   REPLICAS  MIN  MAX  CURRENT-CPU  TARGET-CPU");
    for hpa in &state.hpas {
        out.push_str(&format!(
            "\n{:<7} {:<8} {:<4} {:<4} {:<13.1} {:.1}",
            hpa.name,
            hpa.current_replicas,
            hpa.min_replicas,
            hpa.max_replicas,
            hpa.current_cpu,
            hpa.target_cpu,
        ));
    }
    out
}

fn format_pvcs(state: &ClusterState) -> String {
    let mut out = String::from("NAME       STATUS");
    for pvc in &state.pvcs {
        out.push_str(&format!("\n{:<10} {}", pvc.name, pvc.status.as_str()));
    }
    out
}

fn describe_pod(state: &ClusterState, name: &str) -> (String, ExecutedResult) {
    match state.find_pod(name) {
        Some(pod) => {
            let cause = match pod.root_cause {
                Some(cause) => format!("Root cause: {}", cause.describe()),
                None => String::from("No root cause reported."),
            };
            let output = format!(
                "Name:       {}\nNamespace:  default\nNode:       {}\nStatus:     {}\nRestarts:   {}\n{}\n",
                pod.name,
                pod.node,
                pod.status.as_str(),
                pod.restarts,
                cause
            );
            (output, ExecutedResult::Ok)
        }
        None => not_found("pods", name),
    }
}

fn describe_node(state: &ClusterState, name: &str) -> (String, ExecutedResult) {
    match state.find_node(name) {
        Some(node) => {
            let output = format!(
                "Name:       {}\nCPU:        {:.1}%\nMemory:     {:.1}%\nCondition:  {}\n",
                node.name,
                node.cpu_usage,
                node.mem_usage,
                node.condition.as_str()
            );
            (output, ExecutedResult::Ok)
        }
        None => not_found("nodes", name),
    }
}

fn describe_hpa(state: &ClusterState, name: &str) -> (String, ExecutedResult) {
    match state.find_hpa(name) {
        Some(hpa) => {
            let output = format!(
                "Name:            {}\nCurrent replicas: {}\nMin replicas:     {}\nMax replicas:     {}\nTarget CPU:       {:.1}%\nCurrent CPU:      {:.1}%\n",
                hpa.name,
                hpa.current_replicas,
                hpa.min_replicas,
                hpa.max_replicas,
                hpa.target_cpu,
                hpa.current_cpu
            );
            (output, ExecutedResult::Ok)
        }
        None => not_found("hpas", name),
    }
}

fn describe_pvc(state: &ClusterState, name: &str) -> (String, ExecutedResult) {
    match state.find_pvc(name) {
        Some(pvc) => {
            let output = format!(
                "Name:     {}\nStatus:   {}\n",
                pvc.name,
                pvc.status.as_str()
            );
            (output, ExecutedResult::Ok)
        }
        None => not_found("pvcs", name),
    }
}

fn not_found(resource: &str, name: &str) -> (String, ExecutedResult) {
    let msg = format!("{resource} \"{name}\" not found");
    (String::new(), ExecutedResult::Err(msg))
}

fn delete_pod(state: &mut ClusterState, name: &str) -> (String, ExecutedResult) {
    let mut pod = match state.find_pod(name) {
        Some(p) => p.clone(),
        None => return not_found("pods", name),
    };

    let node_under_pressure = state
        .find_node(&pod.node)
        .map_or(false, |n| n.condition != NodeConditionType::Ready);

    // Deleting a healthy pod on a healthy node is destructively incorrect.
    let is_healthy = pod.status == PodStatus::Running;
    if is_healthy && !node_under_pressure {
        state.pods.retain(|p| p.name != name);
        return (
            format!("pod \"{name}\" deleted (but the pod was healthy — penalty applied)"),
            ExecutedResult::OkDestructive,
        );
    }

    // The Deployment regenerates a new replica: replace the pod with a healthy,
    // Running one. Evicting a pod off a pressured node also relieves that node.
    state.pods.retain(|p| p.name != name);
    if node_under_pressure {
        if let Some(node) = state.find_node_mut(&pod.node) {
            node.resolve_memory_pressure();
        }
    } else if let Some(deployment) = state
        .deployments
        .iter_mut()
        .find(|d| d.name == deployment_prefix(name))
    {
        deployment.rollout_restart();
    }
    pod.status = PodStatus::Running;
    pod.restarts = 0;
    pod.root_cause = None;
    state.pods.push(pod);

    if node_under_pressure {
        (
            format!("pod \"{name}\" evicted from pressured node — node recovered"),
            ExecutedResult::Ok,
        )
    } else {
        (
            format!("pod \"{name}\" deleted — recreated in a healthy state"),
            ExecutedResult::Ok,
        )
    }
}

fn delete_pvc(state: &mut ClusterState, name: &str) -> (String, ExecutedResult) {
    if state.find_pvc(name).is_none() {
        return not_found("pvcs", name);
    }
    if let Some(pvc) = state.find_pvc_mut(name) {
        pvc.resolve();
    }
    (
        format!("persistentvolumeclaim \"{name}\" deleted — re-binding"),
        ExecutedResult::Ok,
    )
}

fn rollout_restart(state: &mut ClusterState, name: &str) -> (String, ExecutedResult) {
    let Some(deployment) = state.find_deployment_mut(name) else {
        return not_found("deployments.apps", name);
    };
    deployment.rollout_restart();
    let ready = deployment.replicas_ready;
    let desired = deployment.replicas_desired;

    // Restore any pod linked to the deployment.
    let prefix = format!("{name}-");
    for pod in &mut state.pods {
        if pod.name.starts_with(&prefix) {
            pod.status = PodStatus::Running;
            pod.restarts = 0;
            pod.root_cause = None;
        }
    }
    (
        format!("deployment.apps/{name} restarted — {ready}/{desired} ready replicas"),
        ExecutedResult::Ok,
    )
}

fn scale_deployment(
    state: &mut ClusterState,
    name: &str,
    replicas: u32,
) -> (String, ExecutedResult) {
    let Some(deployment) = state.find_deployment_mut(name) else {
        return not_found("deployments.apps", name);
    };
    deployment.replicas_desired = replicas;
    deployment.replicas_ready = replicas;
    // Scaling unblocks a stuck HPA.
    if let Some(hpa) = state.find_hpa_mut(name) {
        hpa.resolve();
    }
    (
        format!("deployment.apps/{name} scaled to {replicas} replicas"),
        ExecutedResult::Ok,
    )
}

fn edit_deployment(state: &mut ClusterState, name: &str) -> (String, ExecutedResult) {
    let Some(deployment) = state.find_deployment_mut(name) else {
        return not_found("deployments.apps", name);
    };
    deployment.fix_readiness();
    (
        format!("deployment.apps/{name} edited — readiness probe fixed, rollout recovered"),
        ExecutedResult::Ok,
    )
}

fn help_text() -> String {
    String::from(
        "Available commands:\n  get pods | nodes | hpas | pvcs\n  describe pod|node|hpa|pvc <name>\n  delete pod <name>\n  delete pvc <name>\n  edit deployment <name>\n  scale deployment <name> --replicas=N\n  rollout restart deployment <name>\n  help\n  quit",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cluster::pod::RootCause;

    #[test]
    fn get_pods_lists_all() {
        let mut state = ClusterState::seed_default();
        let (out, res) = execute(&mut state, Command::GetPods);
        assert_eq!(res, ExecutedResult::Ok);
        assert!(out.contains("web-7d9f8c5b4-abcde"));
        assert!(out.contains("Running"));
    }

    #[test]
    fn describe_unknown_pod_errors() {
        let mut state = ClusterState::seed_default();
        let (_out, res) = execute(&mut state, Command::DescribePod("nao-existe".into()));
        assert!(matches!(res, ExecutedResult::Err(_)));
    }

    #[test]
    fn delete_healthy_pod_is_destructive() {
        let mut state = ClusterState::seed_default();
        let (_out, res) = execute(&mut state, Command::DeletePod("web-7d9f8c5b4-abcde".into()));
        assert_eq!(res, ExecutedResult::OkDestructive);
    }

    #[test]
    fn rollout_restart_unknown_errors() {
        let mut state = ClusterState::seed_default();
        let (_out, res) = execute(
            &mut state,
            Command::RolloutRestartDeployment("nao-existe".into()),
        );
        assert!(matches!(res, ExecutedResult::Err(_)));
    }

    #[test]
    fn delete_crashing_pod_heals_cluster() {
        let mut state = ClusterState::seed_default();
        {
            let pod = state.find_pod_mut("web-7d9f8c5b4-abcde").unwrap();
            pod.status = PodStatus::CrashLoopBackOff;
            pod.restarts = 5;
            pod.root_cause = Some(RootCause::OomKilled);
        }
        let (_out, res) = execute(&mut state, Command::DeletePod("web-7d9f8c5b4-abcde".into()));
        assert_eq!(res, ExecutedResult::Ok);
        assert_eq!(state.healthy_pod_count(), 5);
    }

    #[test]
    fn scale_deployment_unblocks_hpa() {
        let mut state = ClusterState::seed_default();
        state.find_hpa_mut("web").unwrap().set_stuck();
        let (_out, res) = execute(
            &mut state,
            Command::ScaleDeployment {
                name: "web".to_string(),
                replicas: 6,
            },
        );
        assert_eq!(res, ExecutedResult::Ok);
        assert!(state.find_hpa("web").unwrap().current_cpu <= 70.0);
    }

    #[test]
    fn edit_deployment_restores_replicas() {
        let mut state = ClusterState::seed_default();
        state
            .find_deployment_mut("web")
            .unwrap()
            .stall_on_readiness();
        let (_out, res) = execute(&mut state, Command::EditDeployment("web".into()));
        assert_eq!(res, ExecutedResult::Ok);
        let dep = state.find_deployment("web").unwrap();
        assert_eq!(dep.replicas_ready, dep.replicas_desired);
    }

    #[test]
    fn evicting_pod_relieves_node_pressure() {
        let mut state = ClusterState::seed_default();
        state
            .find_node_mut("node-a")
            .unwrap()
            .apply_memory_pressure();
        let (_out, res) = execute(&mut state, Command::DeletePod("api-6b4d99d5-pqrst".into()));
        assert_eq!(res, ExecutedResult::Ok);
        assert_eq!(
            state.find_node("node-a").unwrap().condition,
            NodeConditionType::Ready
        );
    }
}
