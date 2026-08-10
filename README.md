# kube-meltdown

A terminal-based game that simulates an on-call shift as a **Platform Engineer**.

You take over a shift and Kubernetes infrastructure incidents start surfacing — pods with `CrashLoopBackOff`, nodes under memory pressure, stuck PVCs, HPAs that won't scale, deployments stalled on readiness probes. You type real `kubectl`-style commands into a simulated terminal panel and must diagnose and resolve each one before its SLA expires.

The game is built in **Rust** with [ratatui](https://ratatui.rs/) (UI) and [crossterm](https://github.com/crossterm-rs/crossterm) (terminal backend).

![kube-meltdown](img/screenshot.png)

---

## Features

- **Real kubectl syntax** — use real K8s workflows (`get`, `describe`, `delete`, `rollout restart`, `scale`, `edit`, `help`), not made-up syntax.
- **Simulated cluster in memory** — pods, nodes, deployments, HPAs and PVCs modeled as plain Rust domain structs.
- **Incident catalog from `scenarios/*.json`** — declarative, add new incident types without touching the main loop.
- **Multiple incident types** — CrashLoopBackOff, node memory pressure, stuck PVC, HPA that won't scale, deployment stalled on a failing readiness probe.
- **Incidents with SLA timer** — a live countdown in the status bar; resolve before the deadline to score.
- **Score & MTTR** — points for resolving within SLA (tiered), penalties for wrong destructive commands (e.g. deleting a healthy pod in production).
- **Full on-call shift** — incidents arrive over a timed shift with increasing frequency; ends on a summary screen.
- **Tutorial mode** — a guided first incident (`--tutorial`).
- **Live status bar** — score, average MTTR, elapsed shift time and SLA countdown.
- **Lateral alerts panel** — Slack-style incident alerts with progressive hints.

---

## Requirements

- [Rust toolchain](https://rustup.rs/) (stable, edition 2021)
- A terminal that supports ANSI (alternate screen + raw mode)

## Build & run

```sh
# Run directly
cargo run

# Run a guided tutorial shift
cargo run -- --tutorial

# Or use the Makefile
make run
```

> Scenarios are loaded from the `scenarios/` directory at runtime, so run the
> game from the project root (or use the Makefile), not via `cargo run
> --manifest-path` from elsewhere.

### Key bindings

| Key | Action |
|-----|--------|
| `q` / `exit` / `quit` (command) | Quit the game |
| `Ctrl+C` or `Esc` | Quit the game |
| `Enter` | Execute the typed command |
| `Backspace` | Delete last character |
| any key (summary screen) | Dismiss the shift summary |

---

## Supported commands

```
get pods | nodes | hpas | pvcs
describe pod <name>
describe node <name>
describe hpa <name>
describe pvc <name>
delete pod <name>
delete pvc <name>
edit deployment <name>
scale deployment <name> --replicas=N
rollout restart deployment <name>
help
quit
```

### Incident types & how to resolve them

| Incident | Diagnosis | Resolution |
|----------|-----------|------------|
| Pod `CrashLoopBackOff` (OOMKilled) | `describe pod <name>` | `delete pod <name>` or `rollout restart deployment <name>` |
| Node under `MemoryPressure` | `describe node <name>` | evict a pod scheduled on that node: `delete pod <name>` |
| PVC stuck in `Pending` | `describe pvc <name>` | `delete pvc <name>` |
| HPA not scaling under high CPU | `describe hpa <name>` | `scale deployment <name> --replicas=N` |
| Deployment stalled on readiness probe | `describe pod <name>` | `edit deployment <name>` |

---

## Solutions for scenario issues

Below are the guided command sequences to diagnose and resolve each
incident type that can surface during a shift. Every solution starts with
read-only commands (`get`, `describe`) to confirm the root cause before any
destructive action — that's the pattern you should always follow on-call.

### 1. Pod `CrashLoopBackOff` (OOMKilled)

The pod keeps crashing because the container is being killed; `describe`
shows `BackOff` + `OOMKilled` as the reason.

```sh
get pods                              # spot the pod in CrashLoopBackOff
describe pod <name>                   # confirm OOMKilled / restart count
delete pod <name>                     # or: rollout restart deployment <name>
```

A fresh replica is created and recovers to `Running`.

### 2. Node under `MemoryPressure`

The node can't schedule new pods because it exceeds its memory request.

```sh
describe node <name>                  # confirm MemoryPressure condition
get pods --field-selector spec.nodeName=<node>  # find a pod on that node
delete pod <name>                     # evict load and relieve the pressure
```

> A running/Pending pod on the node is evicted; clearing memory pressure
> returns the node to `Ready`.

### 3. PVC stuck in `Pending`

The volume can't bind because its StorageClass is missing.

```sh
describe pvc <name>                   # confirm Pending + missing StorageClass
delete pvc <name>                     # remove so a new volume provisions
```

### 4. HPA not scaling under high CPU

CPU is above target but the replica count is stuck.

```sh
describe hpa <name>                   # compare CPU vs target, stuck replicas
scale deployment <name> --replicas=N  # nudge it so the HPA recovers
```

### 5. Deployment stalled on readiness probe

Pod runs but `0 ready` because the readiness probe is misconfigured.

```sh
describe pod <name>                   # probe failure in events
edit deployment <name>                # patch the probe and recover
```

> `delete pod` only patches the symptom; the rollout stays stalled until the
> probe is fixed with `edit`.

---

## Development

### Targets

```sh
make build       # debug build
make run         # run the game
make test        # unit tests
make fmt         # apply rustfmt
make fmt-check   # check formatting without editing
make clippy      # lint with -D warnings
make check       # compile without producing a binary
make release     # optimized build
make install     # install to ~/.cargo/bin
make clean       # remove build artifacts
```

### Project layout

```
src/
  main.rs          # entrypoint, terminal setup, main loop, --tutorial flag
  app.rs           # App: global game state + tick/scheduling/command handling
  game.rs          # shift configuration (duration, pacing)
  cluster/         # domain model: Pod, Node, Deployment, Hpa, Pvc
  incidents/       # scenario model, JSON catalog loader, scheduler, resolver
  commands/        # kubectl-style command parser & executor
  ui/              # ratatui layout & widgets (no game logic) + summary screen
  score.rs         # MTTR, penalties, final score
scenarios/         # JSON incident definitions
```

### Conventions

- `cargo fmt` and `cargo clippy -- -D warnings` must pass before a task is considered done.
- UI code never contains game logic (score computation, incident resolution).
- New incident types follow the declarative catalog pattern — add a JSON file in `scenarios/` plus handlers in the executor/resolver; no changes to the main loop needed.

---

## Roadmap

The game is built in phases. See `CONVENTIONS.md` for the full checklist. Status:

- [x] Phase 0–4: terminal setup, cluster model, static UI, kubectl-style commands, first incident.
- [x] Phase 5: SLA timer, MTTR scoring, destructive-command penalties.
- [x] Phase 6: incident catalog from external JSON files + scheduler selection.
- [x] Phase 7: node memory pressure, stuck PVC, HPA, readiness-probe deployments.
- [x] Phase 8: full on-call shift with increasing incident frequency + summary screen.
- [x] Phase 9: polish, semantic colors, help screen, tutorial mode.
