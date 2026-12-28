# Rust Workspace

The Rust workspace is rooted at `rust/` and currently contains three first-party crates:

| Crate | Responsibility | Status |
|---|---|---|
| `dbsare-foundation` | Shared foundation primitives and contract serialization | Implemented |
| `dbsare-ipc` | Rust-owned local IPC listener/protocol for Linux UDS and Windows named pipes | Implemented for observe-only health/status, lifecycle and telemetry messages |
| `dbsare-telemetry` | Bounded read-only Windows/Linux host, process, network and service collectors | Implemented as the Phase 3 initial slice; remaining hardening/acceptance is open |

This workspace is not a blanket rewrite of Python DBSARE. Python remains authoritative for Core orchestration, Evidence semantics, Brain, Memory, Reasoning, Investigation, Agents, model adapters and workforce logic. Future Rust crates require a native OS, security-boundary, measured throughput/latency or resource-control justification.

## Toolchain and reproducibility

**Current workspace MSRV and CI toolchain: Rust 1.89.0**, pinned by `rust/rust-toolchain.toml` and declared by all current first-party Rust crates. `rust/Cargo.lock` is committed; CI must use locked dependency resolution.

The earlier Phase 1 validation was performed against the historical Rust 1.85.0 baseline. ADR-016 subsequently raised the unified workspace baseline to 1.89.0 to support the bounded Linux systemd D-Bus collector dependency/API. Do not use the historical Phase 1 toolchain value as the current workspace requirement.

## Build contract

Run from the repository root:

```sh
cargo fmt --manifest-path rust/Cargo.toml --all -- --check
cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets -- -D warnings
cargo test --manifest-path rust/Cargo.toml --workspace --locked
```

CI validates formatting, Clippy and tests on Ubuntu and Windows using the pinned toolchain. The telemetry crate also has a Linux-specific `zbus` dependency for bounded systemd D-Bus service discovery; Windows-specific dependencies are isolated behind target configuration.

## Current dependency baseline

- `interprocess = 2.4.11` for local IPC transport.
- `sysinfo = 0.36.1` for bounded host/process information.
- `zbus = 5.12.0` for bounded read-only systemd D-Bus discovery on Linux.
- `serde` and `serde_json` for typed serialization and JSON contract envelopes.
- `widestring = 1.2.1` for Windows API string handling where required.

Exact versions and resolved transitive versions are governed by Cargo manifests, the committed lockfile and ADR-016. Dependency upgrades must preserve Windows/Linux compatibility, resource bounds, license policy and the declared MSRV.

## Boundary and security

- Rust owns local IPC framing, bounded transport behavior and OS peer checks.
- Rust telemetry is read-only and emits versioned shared contracts.
- Python validates and ingests telemetry into Evidence.
- No privileged or modifying OS action is currently exposed.
- The future Phase 5 enforcement broker is a separate planned authority boundary; it is not implemented by the current IPC or telemetry crates.
- Rust and Python exchange versioned contracts and fixtures, not private in-memory structs.
