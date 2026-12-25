# DBSARE Master Plan

**Status:** Approved execution baseline — Owner approval recorded 2026-12-25  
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

## 8. Execution rules

1. Inspect current GitHub state before each implementation phase.
2. Update architecture/contracts before implementation.
3. Implement one vertical slice at a time.
4. Keep changes small, reviewable, and testable.
5. Do not delete or replace existing foundations until parity tests prove the replacement.
6. Add unit, contract, integration, security, and end-to-end tests as appropriate.
7. Record benchmarks before moving performance-sensitive code from Python to Rust.
8. Update this plan and phase status only with repository evidence.
9. No production action or destructive operation without required approval.
10. Do not mark a phase complete based only on documentation or placeholder interfaces.

## 9. Immediate next actions

1. Phase 0 — Architecture consolidation is closed on the approved architecture branch. The canonical architecture, ADR register, execution plan, contracts, status, roadmap, and alignment remediation record have been reconciled against this plan.
2. The Python foundation CI matrix passed on the current branch head in both Push and Pull Request workflows: Ubuntu and Windows, Python 3.10, 3.11, and 3.12. See docs/review/REPOSITORY_ALIGNMENT_AUDIT_2026-12-25.md for run IDs and validation boundaries.
3. Keep SVG browser-rendering review as a documented visual QA follow-up; source files are committed, but rendered appearance has not been independently verified.
4. Prepare Phase 1 — Shared foundation as a separate, reviewable implementation stream: structured logging, stable identifiers, versioned schemas, health/error models, and reproducible Python/Rust build conventions.
5. Before implementation, inspect the existing Python foundations and define the smallest shared contracts needed for IDs, errors, health, configuration, and telemetry envelopes. Avoid duplicating existing functionality.
6. Establish Rust workspace/build conventions alongside Python packaging without rewriting existing Python modules. Add CI build/test jobs for Rust when the workspace is introduced.
7. Keep implementation in a dedicated Phase 1 branch and deliver one tested vertical slice at a time. Do not merge to main without explicit Owner approval.

**Approval boundary:** Owner approval authorizes this architecture and plan as the project baseline. It does not by itself authorize destructive operations, production deployment, external changes, or every future implementation task. Each implementation slice must remain scoped and reviewable.

## 10. Open Architectural Observations

- Select IPC protocol after defining deployment topology and trust boundaries.
- Select graph and long-term memory storage after access-pattern benchmarks.
- Select GUI framework after interaction/API requirements are stable.
- Select sandbox technology after threat model and platform capability review.
- Define exact department and employee roster after capabilities and workload are mapped.
- Define provider priority and routing policy after real capability/price/latency data is available.
- Decide whether Rust components run in-process or as isolated services per subsystem.
