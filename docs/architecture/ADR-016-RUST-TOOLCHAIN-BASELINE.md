# ADR-016 — Rust Toolchain and MSRV Baseline

**Status:** Accepted  
**Date:** 2026-12-26  
**Scope:** Rust workspace and all Windows/Linux CI builds

## Decision

Pin the DBSARE Rust workspace to **Rust 1.89.0** as the minimum supported Rust version (MSRV) and CI toolchain.

- `rust/rust-toolchain.toml` pins `1.89.0`.
- Every first-party Rust crate declares `rust-version = "1.89"`.
- Rust Foundation and Rust–Python IPC CI use the same pinned toolchain.
- `rust/Cargo.lock` is committed and used with locked builds.

## Context

The Phase 3 Linux service collector requires a bounded systemd D-Bus method call. The selected `zbus 5.12.0` API exposes the method-call timeout needed to keep collection bounded. Its resolved dependency graph requires a newer compiler than the former 1.85.0 baseline; the lockfile pins compatible matching zbus/zvariant macro versions.

## Rationale

- Preserve a hard 3-second D-Bus method-call timeout without detached worker threads or unbounded waits.
- Keep one consistent MSRV across Windows and Linux rather than relying on target-dependent compiler versions.
- Make dependency resolution reproducible through the committed lockfile and `--locked` CI.
- Keep the Rust collector dependency graph compatible with the project's cross-platform target.

## Consequences

- Rust contributors must install Rust 1.89.0 or newer.
- CI validates formatting, Clippy, tests, and IPC integration using the pinned toolchain.
- Dependency upgrades must preserve the declared MSRV and pass Windows/Linux CI.
- This decision does not authorize a blanket Rust rewrite or change the approved Rust/Python responsibility boundaries.

## Security and compatibility constraints

- Systemd D-Bus access remains read-only.
- Method calls are bounded; no shell, arbitrary executable, or service modification is introduced.
- A dependency update must not silently raise MSRV. Such a change requires an ADR update and CI validation.
