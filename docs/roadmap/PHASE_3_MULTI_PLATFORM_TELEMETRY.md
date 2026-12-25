# Phase 3 — Multi-Platform Telemetry

**Status:** In progress — initial host/process/network collector and Python Evidence ingestion implemented; Windows/Linux CI passed. Service discovery and remaining Phase 3 acceptance are open.  
**Branch:** `phase-3/multi-platform-telemetry` (based on the validated Phase 2 baseline)  
**Authority:** `plan.md` and ADR-015.

## Goal

Produce bounded, read-only Windows and Linux observations through native/platform-aware Rust collectors, normalize them into shared Telemetry Event v1 envelopes, and ingest them into Python Evidence without granting the collector or its output authority.

## Work packages

### P3.1 — Event contract and privacy baseline

**Status: Implemented in this branch.**

- ADR-015 accepted.
- JSON Schema Draft 2020-12: `schemas/v1/telemetry-event.schema.json`.
- Shared fixtures: `telemetry_host_v1.json`, `telemetry_process_v1.json`, and `telemetry_network_v1.json` under `tests/fixtures/contracts/`.
- Python schema tests cover all three event types, malformed UUIDs, unknown envelope fields, prohibited process fields, and prohibited network address metadata.
- Initial data-minimization baseline excludes command lines, environment variables, usernames, executable paths, working directories, task/thread metadata, file contents, IP addresses, and MAC addresses.

### P3.2 — Rust host/process/network collectors

**Status: Initial slice implemented; Windows/Linux CI passed.**

- Dedicated `dbsare-telemetry` crate.
- Host memory snapshots use pinned `sysinfo 0.36.1` (MSRV 1.75; compatible with Rust 1.85.0).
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

**Status: Pending.**

- Windows: Service Control Manager read-only enumeration.
- Linux: systemd D-Bus read-only enumeration where systemd is available.
- Non-systemd Linux must report service-manager capability as unsupported rather than inventing service state.
- No shell invocation, arbitrary command execution, service start/stop, or configuration changes.

### P3.5 — Capability reporting, lifecycle, and hardening

**Status: Pending.**

- Report supported, unsupported, unavailable, permission-denied, and unhealthy states explicitly.
- Expose collector health and platform capability metadata.
- Bound collection time, memory, process count, event count, and serialized response size; current batch cap is 40 KiB.
- Add Windows/Linux integration tests and malformed/oversized event tests.
- Validate graceful collector shutdown and restart behavior.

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
- [ ] Windows SCM and Linux systemd capability reporting is tested, including unsupported systemd environments.
- [x] Telemetry request/response messages pass Rust/Python contract tests.
- [x] Python Core ingests telemetry into Evidence with correlation and provenance preserved.
- [ ] Limits, timeouts, truncation, permission denial, and unsupported states are tested.
- [x] CI validates the initial Rust and Python telemetry slice on Windows and Linux.
- [x] No modifying or privileged operation is available in the Phase 3 collector/runtime surface.

Phase 3 must not be marked complete until every exit criterion is met.
