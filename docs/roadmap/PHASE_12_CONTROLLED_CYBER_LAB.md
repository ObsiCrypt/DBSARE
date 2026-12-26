# Phase 12 — Controlled Cyber Lab

**Planning status:** Engineering blueprint — documentation only  
**Authority:** `plan.md`; reference: `docs/lab/LAB_ARCHITECTURE.md`

## Objective
Create a repeatable, isolated environment for evaluating DBSARE defensive capabilities against controlled synthetic or intentionally vulnerable systems. The lab must not depend on third-party targets.

## Topology
```text
Scenario Controller
  |-- Attacker Simulator (isolated)
  |-- Victim/Target Systems (isolated)
  |-- Network / Event Sources
  |-- Evidence and Log Collectors
  |-- DBSARE Defender Runtime
  |-- Evaluation Harness
  `-- Artifact and Report Store
```
Network segmentation and egress denial are mandatory. Every target and simulator is lab-owned or explicitly authorized. Lab reset must restore known snapshots and credentials.

## Components
- Lab Orchestrator: create, start, stop, reset and destroy isolated scenarios.
- Scenario Registry: versioned manifests, prerequisites, expected observations and safety classification.
- Target Images: minimal Windows/Linux systems with deterministic state.
- Attacker Simulator: safe, bounded event generation and controlled test actions.
- Telemetry Bridge: capture approved host/process/service/network events.
- DBSARE Adapter: connect telemetry and evidence to the normal application path.
- Evaluation Harness: compare observed behavior to expected ground truth.
- Artifact Store: logs, traces, evidence, metrics and reports with provenance.

## Scenario manifest
Record ID/version, purpose, target image hashes, network topology, resource limits, duration, allowed actions, generated event schedule, expected telemetry, ground truth, cleanup/reset steps, success metrics and safety owner. Scenarios must be deterministic or document nondeterminism.

## Safety constraints
- Isolated virtual network with deny-by-default egress.
- No public IP targets or third-party infrastructure.
- No real credentials or production secrets.
- Explicit CPU/RAM/disk/time limits and emergency stop.
- Snapshot/revert and cleanup verification.
- Scenario actions constrained to harmless synthetic behavior or specifically approved lab-only vulnerable targets.
- Lab access must not become a general-purpose offensive capability.

## Proposed project structure
```text
lab/{orchestrator,scenarios,manifests,images,simulators,telemetry,evaluation,artifacts,safety}/
tests/{lab,e2e}/
```

## Technology selection
Select virtualization/container/sandbox technology only after evaluating Windows/Linux host compatibility, isolation strength, network controls, snapshot/restore, hardware requirements and license. The user's constrained laptop requires low-resource default scenarios and optional remote lab execution; the architecture must not require a high-end local GPU.

## Evaluation metrics
Evidence completeness, telemetry loss, detection quality, entity/relationship accuracy, investigation completion, hypothesis quality, false positives/negatives, policy compliance, approval correctness, action verification, end-to-end latency, CPU/RAM/disk/VRAM, reset reliability and reproducibility.

## Test plan
Test isolation/egress denial, resource limits, scenario manifest validation, image integrity, deterministic reset, emergency stop, artifact provenance, telemetry ingestion, expected event coverage, cleanup, crash recovery and repeated-run variance. Include failure injection for missing collectors, full disk, network partition and target shutdown.

## Exit criteria
- [ ] Lab topology and threat boundary are documented and reviewed.
- [ ] Scenarios run without third-party targets and with egress denied by default.
- [ ] Windows/Linux target coverage matches approved PFE scope.
- [ ] Scenario manifests and target artifacts are versioned and integrity-checked.
- [ ] Reset, cleanup, emergency stop and resource caps are validated.
- [ ] Evidence and reports are reproducible across repeated runs.
- [ ] End-to-end workflows cover telemetry through investigation and dashboard.
- [ ] Safety review passes before any scenario is enabled.

## Dependencies
Depends on Phases 3–11 integration contracts. Provides reproducible ground truth and evaluation evidence for Phase 13. Lab is a validation environment, not a production target or authorization bypass.
