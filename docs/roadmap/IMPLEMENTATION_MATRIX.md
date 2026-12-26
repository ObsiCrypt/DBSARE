# Implementation Matrix — GitHub Repository Source of Truth

**Authority:** ObsiCrypt/DBSARE on GitHub. This matrix describes repository evidence only.

| Capability | Current repository evidence | Target / next step |
|---|---|---|
| Python Core | dbsare/core.py and related modules | Validate lifecycle, boundaries, and integration |
| Rust workspace | `rust/` foundation, IPC and telemetry crates; current MSRV/toolchain 1.89.0; locked dependencies; Windows/Linux CI | Phase 2 observe-only IPC validated; Phase 3 telemetry initial slice validated; enforcement broker remains planned |
| Windows platform | Named-pipe IPC; bounded host/process/network telemetry; read-only SCM service enumeration | Phase 3 deterministic permission-denial, scheduling/lifecycle and full acceptance remain open |
| Linux platform | UDS IPC; bounded host/process/network telemetry; read-only systemd D-Bus service enumeration | Phase 3 live timeout, unsupported-manager, scheduling/lifecycle and full acceptance remain open |
| CLI | dbsare/cli.py | Harden safe entry points |
| Evidence | Evidence modules and JSON collector | Strengthen provenance, integrity, schema versioning |
| Normalization | Normalization foundation | Define canonical event contracts |
| Environment Model | Environment/Brain foundation | Validate entities and relationships |
| Brain | Graph-oriented foundation | Expand query and persistence behavior |
| Memory | Memory abstraction and SQLite foundation | Validate lifecycle, retention, concurrency |
| Correlation | Deterministic correlation foundation | Add contract and regression coverage |
| Reasoning | Reasoning record foundation | Add evidence-grounded evaluation |
| Investigation | State machine and safe planner foundation | Validate complete investigation lifecycle |
| Policy | Policy boundary foundation | Define authoritative enforcement and deny-by-default tests |
| Actions | Restricted action foundation | Rust execution broker remains proposed |
| Audit | Audit model foundation | Expand cross-layer event correlation |
| LLM abstraction | Replaceable backend interface | Universal provider/runtime/capability registry |
| Model groups | Not present as complete system | Implement model group and assignment manager |
| Organization | Not present as complete system | Owner, CEO, employee and delegation runtime |
| GUI | Static dashboard placeholder | Workforce and operations dashboard |
| Voice | Contract foundation | STT/TTS adapters and policy-safe interaction |
| Lab | Synthetic scenario foundation | Isolated reproducible deployment |
| Tests | Python, Rust, and Rust–Python IPC CI pass on Windows/Linux | Expand telemetry, security, and E2E coverage in later phases |
| Qwen3 research | Separate research direction | Keep separate from production runtime |

## Status definitions

- **Present:** repository files exist; behavior may still be incomplete.
- **Implemented:** working behavior exists and is covered by relevant tests.
- **Validated:** reproducible checks pass with recorded evidence.
- **Planned/Proposed:** target only; not implemented.
- **Not present:** no corresponding implementation was found in the reviewed repository.

Do not treat external local directories or separate research repositories as implementation sources of truth.
