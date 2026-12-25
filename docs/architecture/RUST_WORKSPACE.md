# Rust Workspace

The Rust workspace is rooted at `rust/`. Phase 1 uses a deliberately small, standard-library-only crate named `dbsare-foundation` to establish toolchain and contract conventions without duplicating Python subsystems.

## Build contract

Run from the repository root:

```sh
cargo fmt --manifest-path rust/Cargo.toml --all -- --check
cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets -- -D warnings
cargo test --manifest-path rust/Cargo.toml --workspace
```

Minimum and CI-pinned Rust version: 1.85.0 (`rust-version = "1.85"`). The CI workflow checks formatting, Clippy, and tests on Ubuntu and Windows. The crate has no third-party dependencies.

## Boundary

The initial Rust crate contains shared error and audit-event contract primitives, UUIDv4 validation, and deterministic JSON serialization against shared fixtures. It does not implement IPC, telemetry, OS integration, privileged actions, or a Python binding. Cross-language fixture parity currently covers Error and Audit Event v1 only. Health remains produced by the Python runtime. These primitives are not a complete wire contract and do not implement IPC.
