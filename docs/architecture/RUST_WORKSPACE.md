# Rust Workspace

The Rust workspace is rooted at `rust/`. Phase 1 uses a deliberately small, standard-library-only crate named `dbsare-foundation` to establish toolchain and contract conventions without duplicating Python subsystems.

## Build contract

Run from the repository root:

```sh
cargo fmt --manifest-path rust/Cargo.toml --all -- --check
cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets -- -D warnings
cargo test --manifest-path rust/Cargo.toml --workspace
```

Minimum Rust version: 1.85. CI currently installs the stable channel and validates on Ubuntu and Windows. The crate has no third-party dependencies.

## Boundary

The initial Rust crate contains shared error-code and envelope primitives only. It does not implement IPC, telemetry, OS integration, privileged actions, or a Python binding. Cross-language serialization and fixture parity remain Phase 1 acceptance work; these types are not yet a complete wire contract.
