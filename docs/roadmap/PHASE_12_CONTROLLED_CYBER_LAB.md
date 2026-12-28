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

## Detailed engineering specification

### 1. Lab threat model and trust boundaries

Assume a lab guest or simulator may be fully compromised. The design must prevent it from:
- Reaching public networks or non-lab private networks.
- Reading host credentials, Owner files, DBSARE secrets or unrelated project data.
- Modifying host services, host firewall policy or host persistence.
- Accessing other scenarios or guests unless the manifest explicitly permits a bounded lab network path.
- Consuming unbounded CPU, RAM, disk, network, process count or execution time.
- Persisting beyond scenario teardown or snapshot reset.

The host hypervisor/container runtime, host OS, lab controller and artifact store are separate trust boundaries. A guest cannot be trusted to report its own isolation status. Isolation must be enforced and verified by the host.

### 2. Scenario Manifest field inventory

- Stable scenario ID, version, title, purpose and safety classification.
- Author/Owner approval reference and allowed operator identities.
- Target image IDs, immutable digests, OS/version and provenance.
- Topology ID, virtual networks, allowed guest-to-guest flows and default-deny egress policy.
- Resource caps: CPU, RAM, disk, process count, network rate and wall-clock duration.
- Start conditions, deterministic seed, event schedule and allowed simulator operations.
- Expected telemetry/evidence types, ground-truth events and evaluation rules.
- Secrets policy: no production credentials; generated disposable credentials only where necessary.
- Snapshot IDs, reset/cleanup procedure and emergency-stop action.
- Artifact output policy, classification, retention and integrity manifest.
- Scenario revision, compatibility requirements and known nondeterminism.

A manifest must be validated against a strict schema and policy before provisioning. Arbitrary shell scripts or unreviewed executable payloads are not accepted as scenario definitions.

### 3. Isolation architecture decision criteria

Candidate technologies remain unselected until a comparative ADR scores:
- Guest isolation strength and host attack surface.
- Windows 11 and Linux host compatibility.
- Network segmentation, deny-egress enforcement and packet observability.
- Snapshot/revert and cleanup reliability.
- CPU/RAM/disk overhead and operation on the target laptop.
- Headless automation, repeatability and CI suitability.
- Image provenance, license, maintenance and security update cadence.
- Ability to run low-resource synthetic profiles and optional remote lab profiles.

Containers alone must not be assumed to provide VM-equivalent isolation for hostile guests. The chosen architecture must state the threat model it can and cannot contain.

### 4. Scenario lifecycle and orchestration

Proposed run states:
- defined → validated → approved → provisioning → isolation_verified → ready → executing.
- executing → collecting → evaluating → stopping → cleanup → completed.
- Failure/exception states: rejected, aborted, failed, cleanup_required, isolation_failed and outcome_unknown.

Before guest start, the controller verifies image digests, network policy, resource caps, snapshot availability, emergency stop and artifact destination. If any prerequisite is unknown or fails, do not start the scenario.

During execution, monitor host-side resource usage and isolation. On limit breach, unexpected egress, controller loss or emergency stop, terminate according to the approved containment procedure and preserve bounded diagnostic artifacts.

Cleanup verifies that guests, virtual networks, temporary disks, snapshots, processes and credentials are removed or returned to the expected baseline. Cleanup failure remains visible as cleanup_required.

### 5. Network and egress verification

- Default-deny outbound traffic at the host-enforced boundary.
- Explicit allow rules are scenario-specific, destination/port/protocol bounded and time-limited.
- No public IP or third-party target is allowed in scenario manifests.
- Verify egress denial from guest and host observation points.
- Log allowed/denied flow metadata with classification and retention policy.
- DNS, IPv6, alternate interfaces and host-bridge paths must be included in isolation review.
- Network policy is applied before boot and revalidated during run; guest-side firewall rules alone are insufficient.

### 6. Snapshot, reset and artifact integrity

- Base images and scenario snapshots are immutable and pinned by digest.
- Each run uses a disposable overlay or equivalent isolated state.
- Reset returns to a known baseline and verifies image/snapshot digest and expected service state.
- Artifacts include scenario manifest/version, image digests, run ID, host/runtime versions, timestamps and checksums.
- Guest-produced logs are untrusted; host-side collection metadata identifies their source.
- Artifact export follows Phase 4 classification/redaction and Phase 5 approval requirements.
- No credential or host-private file is included in snapshots or artifacts.

### 7. Resource and emergency-stop behavior

- Define hard host-level resource limits and conservative reserve for Windows/Linux host and DBSARE.
- Enforce maximum wall-clock runtime, disk growth and process count.
- Emergency stop must be host-controlled and not depend on guest cooperation.
- Controller heartbeat loss triggers a documented safe-stop policy.
- If host resource pressure threatens stability, stop lower-priority lab work before core host services.
- Remote lab execution, if approved, uses authenticated control and a separate bounded artifact transfer path.

### 8. Phase 12 additional acceptance requirements

- Isolation tests prove default-deny egress across IPv4, IPv6, DNS and alternate interfaces.
- Guest compromise assumptions are reflected in host boundary controls.
- Scenario manifest and image digests are verified before provisioning.
- Host-enforced CPU/RAM/disk/time caps are tested under resource exhaustion.
- Emergency stop works when the guest/controller is unresponsive.
- Cleanup verification detects orphan processes, networks, disks and credentials.
- Repeated reset yields the same baseline within documented nondeterminism.
- Artifact provenance and export classification are verified.
- A reduced laptop profile and any remote profile are independently bounded and documented.

### 9. Owner decisions still open

1. Which isolation technology is acceptable after the comparative ADR?
2. Which scenarios must run locally on the target laptop versus optional remote infrastructure?
3. Which OS images and vulnerable test systems are approved for the PFE?
4. Which exact synthetic/controlled scenario catalogue is in scope?
5. What maximum resource and runtime budget may the lab consume?
6. Which network paths, if any, are allowed between lab guests?
7. What artifact retention and export policy applies to lab runs?
