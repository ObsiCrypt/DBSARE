# DBSARE Master Plan

**Status:** Approved architecture and phase sequence — Owner approval recorded 2026-12-25  
**Current repository activity:** Phase 3–13 engineering blueprint preparation — Markdown documentation only  
**Authority:** Single execution plan for this repository  
**Target platforms:** Windows and Linux  
**Languages:** Rust and Python

## 1. Mission

Build DBSARE as an evidence-grounded AI Cyber Defense Engineer for authorized and controlled environments. It is a complete defensive system, not a chatbot, scanner, SIEM, unrestricted shell agent, or LLM wrapper.

The system observes environments, preserves evidence, models entities and relationships, reasons with explicit uncertainty, investigates, recommends controlled defensive actions, verifies outcomes, retains validated knowledge, and reports auditable results.

## 2. Source of truth

- GitHub repository ObsiCrypt/DBSARE is the sole project source of truth.
- Repository files, code, tests, and documented decisions define current project state.
- Do not use external local state or untracked research projects as implementation evidence.
- A component is Implemented only when implementation exists in this repository. File/interface presence does not mean production completeness.
- A component is Validated only when relevant reproducible checks have passed and evidence is recorded.
- This file is the execution source of truth. docs/MASTER_ARCHITECTURE.md is the architectural source of truth.
- Conflicts are recorded as Architectural Observations and reconciled before implementation.

## 3. Target direction

1. Windows + Linux through platform-specific adapters and shared contracts.
2. Rust for native, performance-sensitive, resource-intensive, and security-enforcement infrastructure.
3. Python for AI, agents, model integration, reasoning, investigation, analytics, and application orchestration.
4. Preserve the existing evidence, Brain, Memory, Reasoning, Investigation, Policy, Audit, and LLM abstraction foundations.
5. Add Organization Engine: Owner, CEO Agent, Departments, Employee Agents, role definitions, delegation, and direct Owner-to-Employee communication.
6. Add universal model integration for supported local and cloud model families through providers, runtimes, and adapters.
7. Add model groups, routing, dynamic assignments, resource-aware scheduling, and Single-Model, Multi-Model, and Hybrid operation.
8. Keep authorization outside model authority. Rust enforcement is the final gate for privileged OS actions.
9. Provide a dashboard for organization, models, permissions, tasks, telemetry, usage, budgets, and audit.
10. Keep separate Qwen3 research separate from production DBSARE runtime.

## 4. Language allocation

### Rust
- Native Windows and Linux collectors and OS adapters where required.
- High-throughput event ingestion, buffering, filtering, and backpressure.
- Process, service, filesystem, and network telemetry adapters.
- Resource monitoring and worker lifecycle supervision.
- Evidence integrity primitives and high-volume transformations where benchmarks justify Rust.
- Privileged execution broker, capability checks, and final enforcement gate.
- IPC/service runtime components where isolation or latency warrants a separate process.

### Python
- DBSARE application/core orchestration.
- Organization, CEO and Employee Agent runtime.
- Model/provider/runtime registry and adapters.
- Model groups, assignments, routing, fallback, and usage analytics.
- Brain, Memory, reasoning, correlation, investigation, and cybersecurity intelligence.
- Reporting, dashboard backend, research integrations, and workflow logic.

### Boundary rule
Do not duplicate a subsystem in both languages. Define a versioned contract and assign one authoritative owner. Use Rust only where native integration, measured throughput/latency, resource control, or a security boundary justifies it. Do not rewrite stable Python components merely to make the codebase Rust-heavy.

## 5. Operating modes

- **Single-Model:** one available model is assigned to the CEO Agent. CEO performs all supported work through task-specific workflows and permissions. No fake model instances or unnecessary employee proliferation.
- **Multi-Model:** dedicated employee agents can use specialized models or model groups.
- **Hybrid:** CEO coordinates; specialized agents/models handle selected work; shared models are allowed subject to queue and resource limits.

A model can serve multiple agents. Agent identity, job, permissions, memory scope, and audit identity are independent of the underlying model. Changing a model must not silently change the agent's authority.

## 6. Security invariants

- Deny by default for modifying operations.
- AI output is a proposal, never authorization.
- Final policy enforcement and execution authorization are outside the LLM and Agent runtime.
- Observation and modification are separate capabilities.
- Sensitive actions require explicit Owner approval according to policy.
- Least privilege, scoped permissions, allowlists, resource limits, isolation, validation, audit, and verification are mandatory.
- External observations and tool outputs are untrusted data.
- No unrestricted autonomous shell.
- Secrets are never placed in prompts, source control, or ordinary logs.

## 7. Master phases

| Phase | Name | Exit criteria |
|---:|---|---|
| 0 | Architecture consolidation | Master architecture, ADRs, contracts, status and plan reconciled |
| 1 | Shared foundation | Build/test conventions, configuration, logging, IDs, schemas and runtime lifecycle |
| 2 | Rust/Python boundary | Versioned IPC/contracts and cross-language contract tests |
| 3 | Multi-platform telemetry | Windows and Linux collectors emit normalized, provenance-preserving events |
| 4 | Evidence and environment | Evidence lifecycle, integrity, normalization, environment model and correlation |
| 5 | Security authority and execution | Deny-by-default policy, Rust enforcement broker, approvals, audit and verification |
| 6 | Universal model integration | Provider/runtime/model registry and capability-aware adapters |
| 7 | Organization and agents | Owner, CEO, roles, employee lifecycle, direct chat, delegation and governance |
| 8 | Model workforce | Groups, assignment modes, routing, fallback, budgets and resource-aware scheduling |
| 9 | Brain, Memory and reasoning | Persistent knowledge, context lifecycle, confidence and evidence-grounded reasoning |
| 10 | Investigation and cyber intelligence | Reproducible investigation lifecycle and defensive analysis workflows |
| 11 | Dashboard and interfaces | GUI, CLI and voice consume the same authorized core APIs |
| 12 | Controlled cyber lab | Isolated reproducible scenarios and end-to-end validation |
| 13 | PFE demonstration and hardening | Measured performance, security evaluation, documentation and reproducible demo |

## 8. Execution and preparation rules

1. Inspect current GitHub state before each phase of work.
2. Reconcile architecture and contracts before implementation.
3. Implement one vertical slice at a time, only after the preparation gate is closed.
4. Keep changes small, reviewable, and testable.
5. Do not delete or replace existing foundations until parity tests prove the replacement.
6. Add unit, contract, integration, security, platform, and end-to-end tests as appropriate.
7. Record benchmarks before moving performance-sensitive code from Python to Rust.
8. Update this plan and phase status only with repository evidence.
9. No production action or destructive operation without required approval.
10. Do not mark a phase complete based only on documentation or placeholder interfaces.

### Current preparation gate — documentation only

The active task is to complete and cross-review the engineering blueprints for Phases 3–13. Until that gate is explicitly closed:

- Permitted changes are Markdown documentation: architecture, phase plans, project trees, contract specifications, dependency research, security/privacy design, data lifecycle, test specifications, acceptance criteria, traceability and planning registers.
- Do not write, modify, generate or commit application implementation code in Rust, Python, frontend, scripts, database migrations, or tool integrations.
- Do not install dependencies or tools, create runtime features, or claim implementation progress from documentation.
- Existing source code and current implementation status remain untouched by this preparation work.
- Record unresolved technical choices as open decisions with options and decision criteria; do not silently promote candidates to approved dependencies.
- Once every Phase 3–13 blueprint passes the documented completeness and consistency review, the repository can move to implementation planning/execution from the beginning of the approved phase sequence. The implementation stage must use the completed blueprints and preserve phase exit gates.

## 9. Current repository evidence and next actions

1. Phase 0 — Architecture consolidation is recorded complete in the repository status.
2. Phase 1 — Shared foundation is recorded complete on `phase-1/shared-foundation`. The repository records Python/Rust UUIDv4 validation, correlation context, observe-only configuration, structured diagnostics with field/message redaction, Error/Audit contracts, Health schema validation, Core lifecycle integration, and cross-language fixtures.
3. Phase 1 validation is recorded against code commit `d031385b0cffa23cc0683a02f08c450e21274eaa`:
   - Python Push [51832593817](https://github.com/ObsiCrypt/DBSARE/actions/runs/51832593817) and Pull Request [51832601334](https://github.com/ObsiCrypt/DBSARE/actions/runs/51832601334): all six Ubuntu/Windows × Python 3.10/3.11/3.12 jobs passed.
   - Rust Push [51832593839](https://github.com/ObsiCrypt/DBSARE/actions/runs/51832593839) and Pull Request [51832601389](https://github.com/ObsiCrypt/DBSARE/actions/runs/51832601389): both operating-system jobs passed on pinned Rust 1.85.0, including formatting, Clippy, and tests.
4. Phase 2 — Rust/Python boundary is recorded complete on `phase-2/rust-python-boundary`. ADR-014 selects Linux UDS + Windows named pipes, Rust `interprocess` 2.4.11, a Python standard-library/ctypes client, OS-level peer controls, versioned JSON framing, bounded I/O and in-flight requests, idempotency, and Core-managed Rust runtime lifecycle. Latest validated code commit recorded by the repository: `db901227a9ea7ad8cd5e1eb34dc5d7b6545e71a9`.
5. Phase 3 — Multi-platform Telemetry remains in progress. The current phase plan records bounded Rust host/process/network collectors, Windows SCM and Linux systemd D-Bus read-only service discovery, Telemetry Event v1, Python validation and Evidence ingestion, and Windows/Linux CI evidence. Live timeout/permission-denial, resource-load and collector lifecycle/restart acceptance items remain open. The phase plan's historical branch reference must be reconciled with the current working branch during the blueprint audit.
6. Phases 4–13 have individual planning documents, but their blueprints remain subject to the cross-document completeness and consistency review tracked in `docs/roadmap/PHASE_PLANNING_STATUS.md`.
7. Continue the documentation-only review using `docs/roadmap/PHASES_3_13_BLUEPRINT_GAP_AUDIT.md`, then reconcile the audit findings and update planning status based on evidence.
8. Do not infer implementation completion from a plan, directory proposal, schema draft, or architecture diagram.

## 10. Open Architectural Observations

- Add protocol negotiation only when a real multi-version peer deployment is introduced; current IPC supports v1 and rejects unsupported versions.
- Select graph and long-term memory storage after access-pattern benchmarks.
- Select GUI framework after interaction/API requirements are stable.
- Select sandbox technology after threat model and platform capability review.
- Define exact department and employee roster after capabilities and workload are mapped.
- Define provider priority and routing policy after real capability/price/latency data is available.
- Preserve the accepted Telemetry Event v1 schema and evolve it only through reviewed, versioned compatibility changes; keep platform capability semantics aligned with the Phase 3 contract.
- Decide whether Rust components run in-process or as isolated services per subsystem.
- Define durable audit ownership, retention, integrity and recovery semantics across Phases 1, 4 and 5.
- Define versioned Agent configuration schemas, model-routing/assignment contracts and lifecycle compatibility before their implementation phases.
