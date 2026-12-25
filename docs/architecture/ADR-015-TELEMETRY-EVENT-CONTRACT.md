# ADR-015 — Multi-Platform Telemetry Event Contract

**Status:** Accepted for Phase 3 implementation  
**Date:** 2026-12-25  
**Owner:** ObsiCrypt  
**Scope:** Read-only Windows + Linux host, process, network-interface, and service telemetry

## Context

Phase 3 needs native platform observations that can cross the Rust/Python boundary without exposing platform-specific structures to the Python application. The contract must preserve event identity, correlation, collection method, timestamps, platform identity, sensitivity, and bounded payload semantics.

The existing Rust toolchain is pinned to 1.85.0. The telemetry dependency must remain compatible with that toolchain and with the user's Windows + Linux target.

## Decision

1. Add a dedicated Rust workspace crate, `dbsare-telemetry`, for read-only collection and normalized event production.
2. Pin `sysinfo = 0.36.1` with default features disabled and only the `system` feature enabled. This release supports Windows and Linux and has an MSRV below the pinned Rust 1.85.0 toolchain.
3. Use one long-lived `sysinfo::System` for host memory only, initialized with `System::new_with_specifics` and refreshed with `refresh_specifics`; never use `new_all` or `refresh_all`. Process enumeration is implemented separately with bounded native APIs: Linux `/proc` selects at most 128 PIDs using a bounded heap; Windows Toolhelp32 enumerates at most 128 process records. Do not enable sysinfo's optional multithread feature.
4. Define Telemetry Event v1 in `schemas/v1/telemetry-event.schema.json`:
   - UUIDv4 event ID and optional UUIDv4 correlation ID.
   - Unix epoch milliseconds for observation time.
   - Explicit Windows/Linux platform and event type.
   - Collector name, version, and collection method.
   - Sensitivity label and a typed event payload.
5. The initial collector slice emits host snapshots and bounded process snapshots through native platform adapters; network-interface byte counters are read separately from Linux `/proc/net/dev` and the Windows IP Helper `GetIfTable` API. Only interface index and byte counters are extracted; MAC/IP fields are never read into DBSARE structures or emitted. Keep each serialized telemetry batch at or below 40 KiB so Windows named-pipe response draining remains reliable; the existing Phase 2 local IPC request/response channel transports events to Python Core.
6. Bound each collection response to at most 128 process records and 32 network interfaces, with a 40 KiB serialized batch cap. Mark the response truncated when limits are reached; never silently imply completeness.
7. Do not read or emit process command lines, environment variables, usernames, executable paths, working directories, task/thread metadata, file contents, IP addresses, or MAC addresses in the initial baseline. Tests assert that event payloads contain only the approved fields. These fields require a separate privacy and authorization review.
8. Service enumeration remains a platform-specific Phase 3 work package: Windows Service Control Manager APIs and Linux systemd D-Bus where available. Do not invoke a shell or arbitrary external command for service discovery. Report unsupported service managers through capability status.
9. Collectors run without elevation by default. Permission-denied, unsupported, unavailable, and unhealthy states must be represented explicitly; missing data is never fabricated.
10. Telemetry is untrusted evidence, not instructions. Collection is read-only and cannot trigger OS modifications or privileged actions.

## Consequences

- Rust owns collection and platform adaptation; Python owns evidence ingestion, normalization, correlation, and investigation workflows.
- Windows and Linux share one event schema while retaining platform-specific capability reporting.
- `sysinfo` is an implementation dependency for host-memory snapshots, not a public DBSARE contract. Process and network collection remain behind separate platform adapters. Each implementation can be replaced after parity tests.
- The first Phase 3 slice does not complete Phase 3. Service discovery, capability reporting, scheduling, lifecycle integration, and full acceptance tests remain required.

## References

- [sysinfo 0.36.1 crate documentation](https://docs.rs/sysinfo/0.36.1/sysinfo/)
- [Rust/Python Boundary — ADR-014](ADR-014-LOCAL-IPC-TRANSPORT.md)
- [Multi-Platform Architecture](MULTI_PLATFORM_ARCHITECTURE.md)
