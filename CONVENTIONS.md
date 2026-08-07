# CONVENTIONS.md — kube-meltdown

> Terminal-based Platform Engineer on-call shift simulator, written in Rust with [ratatui](https://ratatui.rs/).
> The player resolves Kubernetes infrastructure incidents using `kubectl`-style commands against an in-memory simulated "cluster".

This file serves as a conventions reference for use with code agents (opencode, Claude Code, etc). Always read this file in full before generating or changing code.

---

## 1. Project overview

- **Name:** `kube-meltdown`
- **Game objective:** the player takes over an N-hour on-call shift (compressed game time). Infra incidents keep arising (pods in CrashLoopBackOff, nodes under memory pressure, stuck PVC, HPA that won't scale, deployment stalled on readiness probe). The player types `kubectl`-style commands into a simulated terminal panel and must diagnose and resolve each incident before its SLA expires.
- **Win/loss:** scoring by MTTR (time to resolve) and penalty for incorrect destructive commands in production (e.g. deleting the wrong resource).

## 2. Stack and dependencies

- Rust edition 2021, stable toolchain (no nightly).
- `ratatui` (UI) + `crossterm` (terminal/input backend) — the standard combination recommended by ratatui itself.
- `tokio` only if needed for timers/async events; prefer a simple synchronous loop (`std::time` + tick rate) if it suffices.
- `serde` + `serde_yaml` (or `serde_json`) for loading scenarios/incidents from external files.
- `rand` for scenario variation.
- Avoid large/unnecessary dependencies — the project should compile fast and run light on a terminal.

## 3. Module structure

```
src/
  main.rs          # entrypoint, terminal setup, main loop
  app.rs           # struct App: global game state
  cluster/
    mod.rs
    pod.rs         # struct Pod, PodStatus
    node.rs        # struct Node, NodeCondition
    deployment.rs  # struct Deployment
    pvc.rs         # struct Pvc
  incidents/
    mod.rs
    scenario.rs    # scenario/incident definition (trigger, resolution condition, SLA)
    catalog.rs     # catalog of available incidents
  commands/
    mod.rs
    parser.rs      # parse typed string -> Command enum
    executor.rs    # applies Command to ClusterState, produces output
  ui/
    mod.rs
    layout.rs      # layout definition (panels)
    widgets/
      pods_table.rs
      logs_panel.rs
      terminal_input.rs
      alerts_panel.rs
      status_bar.rs
  score.rs         # MTTR calculation, penalties, final score
```

Rule: no file should exceed ~400 lines. If it grows beyond that, break it into submodules.

## 4. Rust code conventions

- Run `cargo fmt` and `cargo clippy -- -D warnings` before considering any task complete. No clippy warning should go unaddressed (or `#[allow]` with an explanatory comment).
- Prefer `enum` + exhaustive `match` over loose booleans to represent state (e.g. `PodStatus::Running | CrashLoopBackOff | Pending | ...`).
- Domain structs (`Pod`, `Node`, `Deployment`) must not depend on UI types (`ratatui::*`). The `ui/` layer depends on `cluster/`, never the other way around.
- Errors: use `thiserror` for domain errors (invalid command parsing, etc). No `unwrap()`/`expect()` outside `main.rs` and tests.
- Name simulated commands exactly as in real `kubectl` (`describe`, `get`, `scale`, `delete`, `logs`, `rollout restart`) to reinforce real K8s learning — don't invent your own syntax.
- Comments in Portuguese or English, either is fine, but keep it consistent within the same file.

## 5. UI conventions (ratatui)

- Layout divided into: pods/nodes table (top), scrollable logs panel (middle), terminal-style command input (bottom), "Slack"-style alerts panel (side).
- Use `Gauge` for node CPU/memory, `List` with selectable state (`ListState`) for navigation, `Paragraph` with scroll for logs.
- Colors should follow real K8s/monitoring semantics: green = Running/Healthy, yellow = Pending/Degraded, red = CrashLoopBackOff/Failed.
- All rendering lives in `ui/`; no game logic (score calculation, incident resolution) should happen inside a `render_*` function.

## 6. Scenario/incident conventions

- Each incident is defined declaratively (ideally in YAML), with: `id`, `description`, `trigger` (when it appears), `sla_seconds`, `resolution_condition` (which sequence/state resolves it), `expected_commands` (to give progressive hints).
- New incidents should be addable without changing the main loop — just add an entry to the catalog.

## 7. Tests

- Logic in `cluster/`, `commands/parser.rs` and `score.rs` must have unit tests (`#[cfg(test)]` in the same file).
- UI needs no automated tests, but the command parser must cover invalid/incomplete command cases.

---

## 8. Progressive implementation checklist (for use with opencode)

Mark each item done before moving to the next. Each stage must compile and run (`cargo run`) by the end.

### Phase 0 — Setup
- [ ] Create project with `cargo new kube-meltdown`
- [ ] Add dependencies in `Cargo.toml` (ratatui, crossterm)
- [ ] Configure `main.rs` with terminal setup/teardown (raw mode, alternate screen) and a basic event loop that only waits for `q` to exit
- [ ] Configure `cargo fmt` + `cargo clippy` on the project (no warnings)

### Phase 1 — Cluster state (no UI yet)
- [ ] Define `struct Pod` with `name`, `status: PodStatus`, `restarts`, `node`, `cpu`, `mem`
- [ ] Define `enum PodStatus` (Running, Pending, CrashLoopBackOff, Completed, Failed)
- [ ] Define `struct Node` with `name`, `cpu_usage`, `mem_usage`, `conditions`
- [ ] Define `struct Deployment` with `name`, `replicas_desired`, `replicas_ready`
- [ ] Define `struct ClusterState` aggregating pods/nodes/deployments
- [ ] Create function `ClusterState::seed_default()` with an initial "healthy" cluster
- [ ] Basic unit tests for state creation

### Phase 2 — Static UI (mockup)
- [ ] Define main layout in `ui/layout.rs` (panel division)
- [ ] Render pods table (static, no interaction) with `Table`
- [ ] Render CPU/memory gauge per node
- [ ] Render empty logs panel (placeholder)
- [ ] Render status/input bar at the bottom

### Phase 3 — Input loop and basic command
- [ ] Capture keyboard (crossterm events) and accumulate typed string in the input bar
- [ ] Implement `commands/parser.rs`: parse `get pods`, `get nodes` (read-only commands first)
- [ ] Implement `commands/executor.rs`: `get pods` returns formatted text in the logs panel
- [ ] Support `Enter` to execute command and `Backspace` to edit

### Phase 4 — First incident (hardcoded)
- [ ] Add fixed scenario: a pod goes into `CrashLoopBackOff` after N seconds of game time
- [ ] Implement `describe pod <name>` showing simulated root cause (e.g. `OOMKilled`, `image pull error`)
- [ ] Implement `delete pod <name>` and `rollout restart deployment <name>` as resolution actions
- [ ] Implement "incident resolved" condition when pod returns to `Running`
- [ ] Show alert in the side panel when incident appears and hide it when resolved

### Phase 5 — Score/SLA system
- [x] Add `sla_seconds` to the incident and a timer visible in the UI
- [x] Calculate MTTR upon resolving the incident
- [x] Penalize incorrect destructive command (e.g. `delete pod` on a healthy pod)
- [x] Display accumulated score in the status bar

### Phase 6 — Incident catalog (external data)
- [x] Model incident as serializable struct (`serde`)
- [x] Move Phase 4 scenario to external YAML/JSON file
- [x] Load incident catalog from a `scenarios/` directory
- [x] Implement random/weighted selection of next incident

### Phase 7 — More incident types
- [x] Node under memory pressure (`MemoryPressure`) affecting scheduling of new pods
- [x] PVC stuck in `Pending` (e.g. non-existent StorageClass)
- [x] HPA that won't scale (high CPU but replicas don't increase) — require `describe hpa`
- [x] Deployment stalled by a misconfigured readiness probe — require simulated `edit deployment` (patch of a specific field)

### Phase 8 — Progression / work day
- [x] Implement a "shift" with total duration (e.g. 8h of game = X real minutes)
- [x] Space incidents across the shift with increasing frequency
- [x] Final on-call summary screen (resolved incidents, average MTTR, final score)

### Phase 9 — Polish
- [x] Adjust colors/theme for visual consistency
- [x] Add help screen (`help` or `?`) listing supported commands
- [x] Add "tutorial" mode with guided first incident
- [x] Final `clippy`/`fmt` review, README with build/run instructions

---

## 9. Rules for the agent (opencode)

- Always implement one whole phase at a time, in the order above, and confirm `cargo run` works before proposing the next phase.
- Never skip Phase 1 (domain modeling) to go straight to the UI.
- When adding a new incident type, follow exactly the data pattern already established in Phase 6 (don't invent a parallel format).
- Prefer extracting to a function/module over duplicating logic between UI panels.
