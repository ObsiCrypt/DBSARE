# Phase 3 — Collector Lifecycle, Scheduling and Hardening Specification

**Status:** Documentation baseline; P3-OD-01–06 ratified 2026-12-28 — implementation and live acceptance remain gated  
**Phase:** 3 — Multi-platform telemetry  
**Authority:** Root `plan.md`, ADR-014, ADR-015 and ADR-016  
**Repository review branch:** `phase-4/evidence-environment`  
**Purpose:** Close the remaining Phase 3 blueprint gaps without claiming that the open runtime tests have passed.

## 1. Current verified baseline

The reviewed repository already contains:
- Rust crate `rust/crates/telemetry` with bounded host, process, network-interface and service collectors.
- Telemetry Event v1 schema at `schemas/v1/telemetry-event.schema.json`.
- Three shared fixtures: host, process and network.
- Python contract validation in `tests/test_telemetry_contract.py`.
- Typed telemetry snapshot IPC and Python Evidence ingestion.
- Windows SCM and Linux systemd D-Bus service discovery.
- Cross-platform Rust and IPC CI workflows for the historical Phase 3 branch.

The following implementation facts are already explicit in ADR-015 and the source:
- 128 process records, 32 network interfaces, and up to 255 service records plus one capability event.
- A 40 KiB serialized telemetry batch cap.
- Windows SCM response buffer cap of 256 KiB.
- Linux systemd D-Bus method timeout of 3 seconds.
- Existing Phase 2 IPC frame cap of 1 MiB and idempotency cache budget of 4 MiB.
- No command line, environment, username, executable path, working directory, task/thread metadata, file content, IP address or MAC address collection.
- Rust owns collection; Python Core validates and ingests events.

These values are existing contract decisions, not new recommendations.

## 2. Phase 3 scope and exclusions

### In scope
- Read-only host, process, network-interface and service observations on Windows and Linux.
- Bounded collector lifecycle, scheduling, cancellation, restart and shutdown.
- Explicit capability and partial-result reporting.
- Event identity, correlation, timestamp and provenance semantics.
- Rust-to-Python transport and bounded Evidence ingestion.
- Deterministic and live integration verification, resource measurement and CI evidence.

### Explicitly out of scope
- Starting, stopping, enabling, disabling or reconfiguring services.
- Shell or arbitrary executable invocation.
- Process command-line, environment, user, executable path or working-directory collection.
- IP/MAC address collection in the initial privacy baseline.
- Privileged collection as a default or hidden fallback.
- Persistent host fingerprinting or hardware-derived tracking identifiers.
- Telemetry-driven authorization or execution.
- Autonomous remediation or any modifying operation.

## 3. Collector ownership and concurrency

### Authoritative ownership

- Rust telemetry runtime owns platform collection and collector lifecycle.
- One long-lived `TelemetryCollector` owns refresh state for host memory and network counters.
- Python Core owns request orchestration, contract validation and Evidence ingestion; it does not independently collect OS telemetry.
- The IPC supervisor owns Rust runtime process lifecycle and transport supervision under Phase 2 contracts.
- No second collector instance may be created for the same runtime scope merely to bypass an in-flight collection.

### Concurrency invariants

1. At most one active snapshot operation per telemetry runtime instance.
2. A concurrent request is rejected immediately with a typed busy result; no waiting queue is used in the initial accepted release.
3. The runtime never spawns unbounded collector workers. The existing 4 MiB idempotency-cache budget is not a queue-capacity definition.
4. A request correlation ID is propagated unchanged to every event in its response.
5. A cancelled or expired request cannot later publish a success response.
6. Shutdown stops new admissions, cancels or drains the active request according to the bounded shutdown policy, closes platform handles and then terminates the runtime.
7. No detached worker may outlive the owning runtime.

### Initial safe scheduling mode

Until an Owner-approved cadence is specified, collection remains **on-demand only**. This avoids inventing a periodic interval or background resource budget. A future periodic scheduler requires a new Owner-approved decision and must use an explicit configuration contract with:
- enabled/disabled state;
- interval and jitter policy;
- per-collector timeout;
- maximum concurrent work;
- queue capacity and overflow behavior;
- cancellation and shutdown deadline;
- resource budget and backpressure policy.

A configured interval must not be inferred from a UI refresh rate or model request frequency.

The initial concurrency policy is ratified in [P3-OD-02](PHASE_3_OWNER_DECISION_PROPOSAL.md). Any later bounded-queue proposal requires workload evidence and a superseding Owner decision.

## 4. Lifecycle state machine

| State | Meaning | Allowed next states |
|---|---|---|
| Stopped | Runtime is not accepting telemetry work | Starting |
| Starting | Runtime initializes collector and platform capability adapters | Ready, Degraded, Stopped |
| Ready | Runtime is available for bounded requests | Collecting, Stopping, Degraded |
| Collecting | One admitted snapshot is being collected | Ready, Degraded, Stopping |
| Degraded | Runtime is alive but one or more collectors are unavailable or repeatedly failing | Ready, Stopping, Stopped |
| Stopping | New work is rejected; active work is cancelled/drained within deadline | Stopped |

Rules:
- A collector-level failure does not silently become an empty successful snapshot.
- Unsupported and permission-denied capabilities are represented as capability results, not fabricated service records.
- Partial collection may return valid events with an explicit partial/truncated status; the contract must distinguish partial from complete.
- A fatal runtime/IPC failure returns a typed error and leaves no false success in Evidence.
- Restart creates a new runtime lifecycle instance; it must not replay an old response as a fresh observation.
- The runtime supervisor applies bounded restart/backoff and a restart budget. Exact backoff values and restart budget require Owner approval or a measured ADR; they are not invented here.

## 5. Cancellation, timeout and shutdown semantics

- Every request has a deadline derived from a monotonic clock.
- Wall-clock timestamps are metadata only and must never be used to enforce timeouts.
- Cancellation is cooperative at collector boundaries. Platform calls that cannot be interrupted must have their own bounded timeout or be isolated behind a bounded adapter.
- Linux systemd D-Bus ListUnits remains bounded by the accepted 3-second method timeout.
- Windows SCM enumeration remains bounded by the fixed 256 KiB response buffer and record cap; API failure and ERROR_MORE_DATA are distinct outcomes.
- A timeout must not be reported as an empty collection.
- A late result after cancellation/deadline is discarded and cannot be ingested.
- Shutdown must have a bounded deadline; exact shutdown deadline and supervisor restart policy remain Owner/ADR decisions.
- Resource exhaustion must fail closed for new admissions and preserve the ability to stop cleanly.

## 6. Time and event identity semantics

### Time
- `observed_at_unix_ms` is UTC Unix epoch milliseconds captured at the start of one snapshot operation.
- Events from the same batch share the batch observation timestamp unless a future schema version explicitly defines per-event sampling times.
- Monotonic time is used for elapsed durations, deadlines, timeout enforcement and scheduling only.
- Wall-clock adjustments must not extend or shorten a monotonic deadline.
- A clock value that cannot be represented is a collection error; it must not be replaced with a fabricated timestamp.
- Ingestion time remains distinct and is owned by the Python Evidence ingestion layer; do not overwrite observation time with ingestion time.

### Identity and correlation
- `event_id` remains a UUIDv4 unique event identifier.
- `correlation_id` identifies the initiating request/workflow and is not a credential.
- Collector name/version/method identify the producer implementation, not the physical host.
- Telemetry Event v1 does not define a stable host identifier. Do not add a hardware fingerprint, hostname-derived global key or other persistent machine identifier in v1.
- If stable installation identity becomes necessary, specify a separate privacy-reviewed, installation-scoped identifier and introduce it only through a versioned contract/ADR.
- PID is only a process observation attribute. PID alone is not a globally stable process identity.

## 7. Capability and partial-result semantics

Capability states already used by the service collector are:
- `available`
- `available-truncated`
- `unsupported`
- `unavailable`
- `permission-denied`

Required interpretation:
- `available`: the requested capability was queried successfully within its bounds.
- `available-truncated`: the query succeeded but one or more explicit bounds limited the returned set.
- `unsupported`: the platform does not provide the selected manager/API capability.
- `unavailable`: the capability should exist but could not be reached or used.
- `permission-denied`: the operating system explicitly denied the required read-only access.

Do not collapse these states into an empty array. A missing service record is not proof that a service does not exist if enumeration was partial, denied, timed out or unsupported.

The existing service capability event uses `name=__capability__`. Future event types must not reuse that sentinel without a schema/contract decision.

## 8. Resource and backpressure policy

### Existing hard bounds
- Process events: 128 maximum per snapshot.
- Network interfaces: 32 maximum per snapshot.
- Service records: 255 maximum plus one capability event.
- Windows SCM response buffer: 256 KiB.
- Serialized telemetry batch: 40 KiB.
- IPC frame: 1 MiB.
- IPC idempotency cache: 4 MiB.

### Required behavior
- Enforce bounds before materializing large collections wherever possible.
- Preserve deterministic truncation and expose it in the response.
- Never silently drop an event while claiming a complete snapshot.
- Do not retry a resource-exhausted request without a bounded retry policy.
- Reject or defer new requests when the configured queue/resource budget is exhausted.
- Record collection duration, event count, serialized bytes, truncation and failure category as internal diagnostics without adding prohibited host/user data.
- Diagnostics must be redacted and must not include payloads, secrets or command-line/process-private fields.

### Measurements still required
The repository does not yet record an accepted CPU, memory, collection-latency or restart-recovery threshold for Phase 3. Benchmarks must capture:
- OS, runner/hardware class, Rust toolchain and dependency lock;
- process/interface/service population;
- cold and warm collection duration;
- peak and steady-state memory;
- serialized batch size and truncation;
- CPU impact over repeated snapshots;
- runtime restart and shutdown duration.

Do not mark performance acceptance until the Owner approves thresholds or accepts a documented hardware-relative baseline.

## 9. Failure-injection and integration-test design

### Linux D-Bus timeout
- Use an isolated test D-Bus daemon and a controlled fake `org.freedesktop.systemd1` service.
- Provide a normal response, delayed response beyond the configured deadline, malformed response body and service disappearance.
- Assert bounded completion, explicit unavailable/timeout behavior, no unbounded worker and no fabricated service list.
- Keep this isolated from the host's real systemd manager.

### Windows SCM permission denial
- Introduce a test seam around the SCM API boundary in a later implementation slice.
- Inject the documented access-denied result (ERROR_ACCESS_DENIED) and assert `permission-denied` capability reporting.
- Keep a separate optional live read-only check on the standard CI runner; do not mutate machine-wide service ACLs to manufacture denial.
- Assert handles are closed on success, partial enumeration and error paths.

### Resource load
- Use deterministic synthetic process/service/interface populations at, below and above each accepted record cap.
- Run repeated snapshots and capture memory/latency/CPU evidence.
- Verify byte cap remains 40 KiB, truncation is explicit and no unbounded allocation occurs before truncation.
- Add Owner-approved thresholds only after baseline measurements.

### Lifecycle and restart
- Exercise start, ready, collect, cancellation, collector failure, degraded state, recovery, stop and restart.
- Inject a slow collector, panic/error, IPC disconnect, response-ack timeout and runtime termination during collection.
- Assert no duplicate ingestion, no stale success, no orphan worker and no request accepted after Stopping.
- Verify idempotency behavior across retry and restart boundaries.

## 10. Phase 3 test inventory

The following are required planned tests, not claims that these tests already exist or have passed.

| Test ID | Scenario | Expected result | Target location |
|---|---|---|---|
| P3-SM-001 | One admitted collection | One bounded batch, shared correlation | `rust/crates/telemetry` unit tests |
| P3-SM-002 | Concurrent request while busy | Serialized or typed busy response; no second collector | Rust runtime/supervisor tests |
| P3-SM-003 | Cancellation before collection | No platform call and no Evidence ingestion | Rust/Python IPC integration |
| P3-SM-004 | Cancellation during collection | Late result discarded | Rust runtime integration |
| P3-SM-005 | Deadline expiry | Typed timeout/partial state, never empty success | Platform adapter integration |
| P3-SM-006 | Linux D-Bus normal response | Valid service events and capability state | Linux integration harness |
| P3-SM-007 | Linux D-Bus delayed response | Bounded timeout and unavailable capability | Private D-Bus integration |
| P3-SM-008 | Linux D-Bus service disappearance | Explicit unavailable result | Private D-Bus integration |
| P3-SM-009 | Windows SCM access denied | permission-denied capability | Windows adapter tests |
| P3-SM-010 | Windows SCM partial enumeration | Explicit truncation; handles closed | Windows adapter tests |
| P3-SM-011 | Non-systemd Linux | unsupported capability; no fabricated services | Linux platform test |
| P3-SM-012 | Process count above 128 | At most 128 process events; truncated=true | Rust collector tests |
| P3-SM-013 | Interface count above 32 | At most 32 interface events; truncated=true | Rust collector tests |
| P3-SM-014 | Service count above 255 | At most 255 records plus capability event | Rust collector tests |
| P3-SM-015 | Serialized batch exceeds 40 KiB | Deterministic reduction or typed failure | Rust collector tests |
| P3-SM-016 | Repeated snapshots under load | Resource measurements and bounded output | Windows/Linux stress tests |
| P3-SM-017 | Collector failure then recovery | Degraded then Ready; no false empty success | Rust lifecycle tests |
| P3-SM-018 | Runtime termination during collection | No orphan worker or stale success | IPC integration tests |
| P3-SM-019 | Shutdown during active request | Bounded drain/cancel and clean stop | Rust supervisor tests |
| P3-SM-020 | Restart and retry | No duplicate Evidence ingestion; correlation preserved | Rust/Python integration tests |

## 11. CI and evidence requirements

The current workflow files target the historical Phase 3 branch, not the current Phase 4 review branch. This is a branch-trigger configuration fact, not evidence that the Phase 3 tests are failing.

Before Phase 3 acceptance:
1. Confirm the intended Phase 3 branch head and merge ancestry.
2. Ensure the Phase 3 CI workflows run against the final candidate commit on both `ubuntu-latest` and `windows-latest`.
3. Preserve pinned Rust 1.89.0 and locked dependency resolution.
4. Run Rust formatting, Clippy, workspace tests, Python contract tests and Rust–Python IPC integration.
5. Add the deterministic D-Bus/SCM failure tests and lifecycle/restart suite.
6. Attach workflow run IDs, commit SHA, OS, toolchain and artifact links to the acceptance record.
7. Record any unavailable live integration environment as an explicit limitation, not a passed test.

The current workflows do not by themselves prove Phase 3 exit because they do not yet include all P3-SM-001–020 scenarios.

## 12. Owner decisions and closure conditions

Conservative recommendations and decision consequences for P3-OD-01–06 are consolidated in [Phase 3 Owner Decision Proposal](PHASE_3_OWNER_DECISION_PROPOSAL.md).

| ID | Decision | Safe default pending approval |
|---|---|---|
| P3-OD-01 | Periodic collection cadence and jitter | On-demand only |
| P3-OD-02 | Maximum queue capacity and busy-request policy | Single active request; reject/serialize; no unbounded queue |
| P3-OD-03 | Shutdown deadline and restart/backoff budget | Bounded, but numeric values remain open |
| P3-OD-04 | CPU, memory and latency acceptance thresholds | Measure first; do not invent thresholds |
| P3-OD-05 | Stable host/installation identity requirement | No persistent host identifier in Telemetry Event v1 |
| P3-OD-06 | Whether live privileged/denied SCM integration is required in CI | Use deterministic API-boundary injection; no ACL mutation |

A general instruction to complete Phase 3 does not supply a periodic cadence, numeric resource threshold, restart budget or privacy approval for stable host identification. These remain explicit decisions.

## 13. Phase 3 exit checklist

- [x] Telemetry Event v1 schema, privacy baseline and shared host/process/network fixtures exist.
- [x] Initial bounded Rust host/process/network collectors exist.
- [x] Windows SCM and Linux systemd read-only discovery exists with capability reporting.
- [x] Typed IPC request/response and Python Evidence ingestion exist.
- [x] Existing deterministic bounds, schema, correlation and capability tests exist.
- [ ] P3-SM-001–020 are implemented and executed with recorded results.
- [ ] Live or isolated D-Bus timeout behavior is verified.
- [ ] SCM access-denied behavior is verified through a deterministic test seam.
- [ ] Collector scheduling, cancellation, restart, shutdown and recovery are verified.
- [ ] Windows/Linux resource measurements meet Owner-approved thresholds.
- [ ] Final CI evidence and residual limitations are accepted by the Owner.

**Phase 3 remains In Progress until all required exit items are evidenced.** This specification closes documentation gaps; it does not close runtime acceptance or the root Phases 3–13 preparation gate.
