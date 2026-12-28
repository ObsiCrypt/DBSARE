# Phases 3–13 — Technology and Dependency Selection Plan

**Planning status:** Research and selection framework — documentation only; conservative Owner policy baselines ratified 2026-12-28  
**Authority:** `plan.md`, `docs/MASTER_ARCHITECTURE.md`, accepted ADRs  
**Rule:** Candidate technologies listed here are not automatically approved dependencies. Owner-ratified policy defaults constrain selection, but technology adoption still requires an ADR, pinned versions, compatibility and license review. See [Phases 5–13 Owner Decision Baseline](PHASES_5_13_OWNER_DECISION_BASELINE.md).

## 1. Approved language allocation

- **Rust:** native Windows/Linux telemetry, high-throughput bounded pipelines where measured, resource monitoring, local IPC infrastructure and final privileged-action enforcement.
- **Python:** Core orchestration, Agents, model/provider/runtime adapters, Brain, Memory, Reasoning, Investigation, analytics, reporting and initial API/dashboard backend.
- **Shared contracts:** versioned JSON Schema and fixtures validated by both languages.
- No blanket rewrite. Each subsystem has one authoritative language owner.

## 2. Cross-cutting baseline

| Concern | Preferred baseline | Selection/approval gate |
|---|---|---|
| Contracts | JSON Schema, versioned fixtures | Define schema compatibility and size limits |
| Local IPC | Existing Phase 2 Linux UDS / Windows named pipes | Preserve peer controls, bounded framing and backpressure |
| Python packaging | Existing repository packaging and pinned CI matrix | Confirm Python version support and lock strategy |
| Rust workspace | Existing Cargo workspace and accepted toolchain ADRs | Resolve workspace/MSRV documentation drift before adding crates |
| Logging | Structured, bounded, redacted diagnostics | Verify secret and PII redaction |
| IDs/correlation | Existing UUID/correlation foundation | Cross-language fixture parity |
| Persistence | Existing SQLite foundation behind repositories | Benchmark before adding another database |
| Tests | pytest, Cargo tests, schema/contract fixtures, Windows/Linux CI | Reproducible CI evidence |
| Secrets | OS credential facilities or encrypted secret store | Threat model, rotation and recovery design |
| Documentation | Markdown plans, ADRs, diagrams and acceptance records | Keep implementation status separate from plan status |

## 3. Phase-specific candidates and gates

| Phase | Candidate technologies/components | Decision gate |
|---:|---|---|
| 3 | Rust platform APIs; `sysinfo`; Windows SCM APIs; Linux systemd D-Bus via `zbus`; existing IPC | Platform parity, bounded collection, privacy and timeout tests |
| 4 | Python standard library hashing/SQLite; JSON Schema; optional content-addressed blob store | Evidence volume, integrity, query and retention benchmarks |
| 5 | Rust broker; OS ACL/identity APIs; bounded operation registry; cryptographic receipt mechanism | Threat model, peer authentication, key custody and bypass testing |
| 6 | Existing OpenAI-compatible adapter; candidate local runtimes: llama.cpp, Ollama, LM Studio, Transformers, vLLM, ONNX Runtime; selected cloud APIs | Contract parity, actual capability tests, hardware, licensing, privacy and price semantics |
| 7 | Python Agent/task runtime; human-readable `AGENT.md` plus versioned structured JSON runtime definition | Stable identity, context isolation, task lifecycle and governance tests |
| 8 | Python scheduler/queue; Rust resource telemetry | Deterministic routing, concurrency, memory/VRAM admission and budget tests |
| 9 | SQLite initial persistence; optional graph engine only after benchmark | Traversal/query workload, memory footprint, backup and migration tests |
| 10 | Python workflow/state machine; explicit intelligence provider adapters | Source attribution, authorization, rate limits and reproducible investigations |
| 11 | Candidate Python API framework and frontend/desktop framework | ADR after API, accessibility, packaging, security and resource comparison |
| 12 | Virtualization/container/sandbox candidates and synthetic event generators | Isolation strength, deny-egress, snapshot/reset, Windows/Linux compatibility |
| 13 | Existing CI, static analysis, benchmark and artifact tooling | Reproducibility, provenance, security and measured acceptance |

## 4. Dependency selection requirements

For every new runtime or development dependency, record:
- Purpose and owning subsystem.
- Exact version and supported Python/Rust/OS versions.
- License and redistribution obligations.
- Maintenance activity, security policy and known advisories.
- Transitive dependency impact and supply-chain verification.
- CPU/RAM/disk/GPU/VRAM impact.
- Offline behavior and installation footprint.
- API stability, migration and replacement strategy.
- Test coverage and fallback if unavailable.

Avoid dependencies that duplicate existing platform or standard-library functionality without a measurable benefit.

## 5. Hardware-aware requirements

The system must support a CPU-only and low-memory operating mode. Local model inference is optional. Use bounded concurrency, lazy model loading, queueing, model unload, resource admission and graceful degradation. GPU/VRAM availability must never be assumed. Heavy lab scenarios may be optional or run on a separate authorized host.

## 6. Open decisions requiring ADRs

- Evidence blob storage and long-term retention.
- Graph storage/query engine, if SQLite abstractions become insufficient.
- Approval receipt format, signing keys and key custody.
- Supported initial local model runtime and first cloud provider, selected after target-hardware, provider-policy and conformance evidence.
- Structured Agent JSON Schema versioning, hot-reload/rollback mechanics and migration compatibility.
- Detailed scheduler fairness/queue algorithm, measured resource reservations and numeric admission limits.
- GUI framework, API transport and desktop packaging.
- Lab virtualization/sandbox technology and network isolation.
- Installer, upgrade, rollback and service account strategy.

## 7. Dependency approval rule

No candidate in this document is an approved dependency solely by being listed. The owning phase must compare candidates, record an ADR where architecture/security is affected, pin a version, validate Windows/Linux compatibility, add license/security checks and provide reproducible tests before adoption.
