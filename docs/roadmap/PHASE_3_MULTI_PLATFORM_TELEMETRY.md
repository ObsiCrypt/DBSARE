# Phase 3 — Multi-Platform Telemetry

**Status:** In progress — host/process/network collectors, Windows SCM and Linux systemd D-Bus service discovery, capability events, and Python Evidence ingestion implemented; Windows/Linux CI passed. Scheduling/lifecycle and remaining hardening criteria are open.  
**Implementation history:** The original Phase 3 work was associated with `phase-3/multi-platform-telemetry`. The current documentation review is being performed on `phase-4/evidence-environment`; branch labels are historical references, not a claim about the current checked-out branch.  
**Authority:** `plan.md`, ADR-014, ADR-015 and ADR-016.  
**Lifecycle/hardening specification:** [Phase 3 Collector Lifecycle, Scheduling and Hardening](PHASE_3_LIFECYCLE_SCHEDULING_AND_HARDENING.md).  
**Owner decision proposal:** [Phase 3 Owner Decision Proposal](PHASE_3_OWNER_DECISION_PROPOSAL.md).

## Goal

Produce bounded, read-only Windows and Linux observations through native/platform-aware Rust collectors, normalize them into shared Telemetry Event v1 envelopes, and ingest them into Python Evidence without granting the collector or its output authority.

## Work packages

### P3.1 — Event contract and privacy baseline

**Status: Implemented in the repository baseline.**

- ADR-015 accepted.
- JSON Schema Draft 2020-12: `schemas/v1/telemetry-event.schema.json`.
- Shared fixtures: `telemetry_host_v1.json`, `telemetry_process_v1.json`, and `telemetry_network_v1.json` under `tests/fixtures/contracts/`.
- Python schema tests cover all three event types, malformed UUIDs, unknown envelope fields, prohibited process fields, and prohibited network address metadata.
- Initial data-minimization baseline excludes command lines, environment variables, usernames, executable paths, working directories, task/thread metadata, file contents, IP addresses, and MAC addresses.

### P3.2 — Rust host/process/network collectors

**Status: Initial slice implemented; Windows/Linux CI passed.**

- Dedicated `dbsare-telemetry` crate.
- Host memory snapshots use pinned `sysinfo 0.36.1` (MSRV 1.75). Workspace MSRV is Rust 1.89.0 under ADR-016 to support bounded `zbus 5.12.0` method calls.
- Process snapshots use bounded native enumeration: Linux `/proc` with a bounded PID heap; Windows Toolhelp32 with a 128-record cap. Metrics unavailable on a platform are explicitly `null`.
- Network counters use Linux `/proc/net/dev` and Windows IP Helper `GetIfTable`; the adapter extracts only interface index/name and byte counters, not MAC/IP data.
- Host snapshot, bounded process snapshots, and network-interface counters.
- One long-lived host-memory collector state; `new_with_specifics` / `refresh_specifics` only. Process enumeration is independently bounded before event materialization.
- No command line, environment, executable path, working directory, user, or task/thread metadata is read or emitted.
- No optional multithread feature.
- Limits: 128 process events and 32 interface events per snapshot; truncation is explicit.
- Serialized telemetry batch hard cap: 40 KiB, with further truncation if necessary to preserve Windows named-pipe transport reliability.
- No command-line, environment, user, executable-path, working-directory, task/thread, IP-address, or MAC-address collection or refresh.
- Rust tests use the shared fixture and verify event bounds and data minimization.

### P3.3 — IPC transport and Python Evidence ingestion

**Status: Implemented and Windows/Linux CI-validated.**

- Added typed telemetry snapshot request/response messages to the existing local IPC envelope.
- Rust remains the collection owner; Python Core validates each event and ingests it into Evidence.
- The request correlation ID is preserved on every emitted event and checked by Python.
- For telemetry snapshot responses, the client sends a `response_ack` envelope after fully reading the response; Rust keeps the named-pipe endpoint alive until acknowledgement or bounded timeout. Health and shutdown retain the Phase 2 response flow.
- The operation remains read-only and bounded by the Phase 2 1 MiB frame limit, 40 KiB telemetry batch cap, and 4 MiB idempotency cache budget.

### P3.4 — Service discovery

**Status: Implemented; capability and platform tests pass, with remaining deterministic hardening tests open.**

- Windows: read-only Service Control Manager enumeration through `OpenSCManagerW` and `EnumServicesStatusExW`, using enumerate-only access. Output is capped at 255 services plus one capability event; the response buffer is capped at 256 KiB.
- Linux: read-only systemd D-Bus `ListUnits` through pinned `zbus 5.12.0`; only `.service` units are emitted, capped at 255 plus one capability event. The D-Bus method-call timeout is 3 seconds.
- A `service.snapshot` capability event uses the reserved name `__capability__` and explicit states such as `available`, `available-truncated`, `unsupported`, `unavailable`, and `permission-denied`. It does not fabricate a service state.
- Non-systemd Linux reports the systemd manager as unsupported. A present systemd marker without a usable bus reports unavailable.
- No shell invocation, arbitrary command execution, service start/stop, or configuration changes.

### P3.5 — Capability reporting, lifecycle, and hardening

**Status: Partially implemented.**

The detailed lifecycle, concurrency, cancellation, shutdown, timestamp, capability, backpressure and failure-injection contract is specified in [Phase 3 Collector Lifecycle, Scheduling and Hardening](PHASE_3_LIFECYCLE_SCHEDULING_AND_HARDENING.md). Until a cadence is approved, the safe scheduling baseline is on-demand only. The specification defines planned tests P3-SM-001–020 and distinguishes existing deterministic tests from still-unexecuted integration acceptance.

- Platform capability metadata is emitted for Windows SCM and Linux systemd.
- Service enumeration is bounded by event count, buffer size, and D-Bus timeout; the serialized telemetry batch remains capped at 40 KiB.
- Rust unit tests exercise platform capability reporting and Windows service-state normalization; cross-platform CI passes.
- Deterministic service-record count/truncation, capability-state mapping, configured 3-second D-Bus deadline, and Windows service-state normalization tests are implemented.
- Live D-Bus timeout, SCM permission-denial, resource-load, and service-manager lifecycle/restart tests remain open.

## Existing CI evidence reviewed on 2026-12-28

The following GitHub Actions runs completed successfully on the Phase 3 branch at commit `e2e2ef8de96ec88e5851c7a65b64aeeb2fc3a70a`:

- [Python foundation tests — run 52357437888](https://github.com/ObsiCrypt/DBSARE/actions/runs/52357437888): six successful jobs across Windows/Linux and Python 3.10/3.11/3.12.
- [Rust foundation checks — run 52357437972](https://github.com/ObsiCrypt/DBSARE/actions/runs/52357437972): successful Windows and Ubuntu jobs, including formatting, Clippy and workspace tests.
- [Rust–Python IPC integration — run 52357438001](https://github.com/ObsiCrypt/DBSARE/actions/runs/52357438001): successful Windows and Ubuntu integration jobs.

The reviewed telemetry implementation source, telemetry schema, telemetry contract tests, IPC integration test and Cargo lockfile match the Phase 4 review branch at the time of comparison. The telemetry crate manifest differs only in the package license metadata (`MIT` on the historical Phase 3 branch versus the proprietary license reference on the Phase 4 review branch); dependency declarations are otherwise the same.

**Evidence boundary:** These successful runs validate the code and tests that existed at the cited commit. They do not include the still-missing P3-SM-001–020 lifecycle/failure-injection suite, nor do they prove live D-Bus timeout, SCM access-denial, load, cancellation, restart or shutdown acceptance. They must not be used to mark Phase 3 complete.

## Security and privacy invariants

1. Telemetry is untrusted evidence, never an instruction or permission grant.
2. Collection is read-only and runs without elevation by default.
3. No collector may launch a shell or arbitrary executable.
4. No privileged action or service modification is exposed by this phase.
5. Missing, denied, unsupported, or partial data must be represented explicitly.
6. Event IDs and correlation IDs are identifiers, not credentials.
7. Process and network metadata are classified as internal; any expansion in collected fields requires an explicit schema/privacy review.
8. Bounded collection and transport limits are mandatory; truncation must be visible.

## Exit criteria

- [x] Windows and Linux host snapshots pass the shared v1 schema.
- [x] Windows and Linux process snapshots pass the shared v1 schema and data-minimization tests.
- [x] Windows and Linux network-interface counters pass the shared v1 schema.
- [x] Windows SCM and Linux systemd capability reporting is exercised by Windows/Linux tests, including explicit unsupported/unavailable capability states.
- [x] Telemetry request/response messages pass Rust/Python contract tests.
- [x] Python Core ingests telemetry into Evidence with correlation and provenance preserved.
- [x] Deterministic service-record limits/truncation, capability mapping, configured D-Bus timeout, and Windows state normalization are unit-tested.
- [ ] P3-SM-001–020 are implemented and executed, including isolated D-Bus timeout, deterministic SCM access-denied, resource-load, scheduling/cancellation, lifecycle/restart and shutdown scenarios; see the lifecycle/hardening specification.
- [x] CI validates host/process/network and Windows SCM/Linux systemd service collectors, Python contracts, and Rust–Python IPC on Windows and Linux.
- [x] No modifying or privileged operation is available in the Phase 3 collector/runtime surface.

Phase 3 must not be marked complete until every exit criterion is met.
