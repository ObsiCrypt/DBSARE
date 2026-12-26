# Phase Planning Readiness — Phases 3–13

**Purpose:** Track completeness of the engineering blueprint separately from implementation status.  
**Authority for phase order and names:** repository root `plan.md`.  
**Important:** A prepared plan is not implemented code and does not satisfy a phase's implementation exit criteria.

## Planning-only work boundary

The current preparation activity creates and revises Markdown documentation only: architecture, implementation plans, project trees, contracts, technology/dependency decisions, security, data lifecycle, test specifications, acceptance criteria and dependencies.

No application source code, database implementation, runtime feature, tool installation or implementation work is authorized during this preparation stage. Existing repository code is left unchanged.

## Phase planning register

| Phase | Approved name | Planning document | Blueprint status | Planning coverage | Implementation status (separate) |
|---:|---|---|---|---|---|
| 3 | Multi-platform telemetry | [Phase 3 plan](PHASE_3_MULTI_PLATFORM_TELEMETRY.md) | Existing plan; review pending | Collector scope, privacy, contracts, lifecycle, tests, exit criteria | In progress; see [Phase Status](PHASE_STATUS.md) |
| 4 | Evidence and environment | [Phase 4 plan](PHASE_4_EVIDENCE_AND_ENVIRONMENT.md) | Draft prepared; review pending | Evidence lifecycle, provenance, integrity, normalization, storage, correlation | Partial foundation |
| 5 | Security authority and execution | [Phase 5 plan](PHASE_5_SECURITY_AUTHORITY_AND_EXECUTION.md) | Draft prepared; review pending | Identity, permissions, approvals, Rust broker, bounded execution, verification | Partial policy foundation |
| 6 | Universal model integration | [Phase 6 plan](PHASE_6_UNIVERSAL_MODEL_INTEGRATION.md) | Draft prepared; review pending | Providers, models, runtimes, adapters, capability validation, secrets and usage | Partial adapter foundation |
| 7 | Organization and agents | [Phase 7 plan](PHASE_7_ORGANIZATION_AND_AGENTS.md) | Draft prepared; review pending | Owner/CEO/employee model, lifecycle, messaging, delegation and governance | Not started |
| 8 | Model workforce | [Phase 8 plan](PHASE_8_MODEL_WORKFORCE.md) | Draft prepared; review pending | Groups, assignment precedence, routing, scheduling, budgets and fallback | Not started |
| 9 | Brain, Memory and reasoning | [Phase 9 plan](PHASE_9_BRAIN_MEMORY_AND_REASONING.md) | Draft prepared; review pending | Knowledge model, memory lifecycle, evidence-grounded reasoning and evaluation | Partial foundation |
| 10 | Investigation and cyber intelligence | [Phase 10 plan](PHASE_10_INVESTIGATION_AND_CYBER_INTELLIGENCE.md) | Draft prepared; review pending | Case lifecycle, scope, timelines, hypotheses, intelligence adapters and reports | Partial foundation |
| 11 | Dashboard and interfaces | [Phase 11 plan](PHASE_11_DASHBOARD_AND_INTERFACES.md) | Draft prepared; review pending | Dashboard, API, CLI, voice, authorization and accessibility | Partial placeholders |
| 12 | Controlled cyber lab | [Phase 12 plan](PHASE_12_CONTROLLED_CYBER_LAB.md) | Draft prepared; review pending | Isolation, topology, scenario manifests, safety, reset and evaluation | Synthetic foundation only |
| 13 | PFE demonstration and hardening | [Phase 13 plan](PHASE_13_PFE_DEMONSTRATION_AND_HARDENING.md) | Draft prepared; review pending | Security, reliability, portability, benchmarks, demo and release evidence | Not started |

## Planning completeness criteria

A phase blueprint is considered prepared only when it defines:
- Goal, scope, explicit exclusions and dependencies.
- Component responsibilities and authoritative Rust/Python ownership.
- Logical project tree and module boundaries.
- Data contracts, interfaces and lifecycle.
- Candidate technologies/dependencies with rationale and unresolved decisions.
- Security, privacy, trust boundaries and failure behavior.
- Unit, contract, integration, security, platform and end-to-end test plan as applicable.
- Measurable acceptance criteria and handoff conditions.

## Shared engineering references

- [Cross-phase contracts](PHASES_3_13_CROSS_PHASE_CONTRACTS.md) — contract producers/consumers, Rust/Python ownership, trust boundaries, integration order and compatibility.
- [Technology and dependency plan](PHASES_3_13_TECHNOLOGY_AND_DEPENDENCY_PLAN.md) — approved language allocation, candidate technology matrix, dependency selection gates, hardware constraints and open ADRs.
- [Master implementation roadmap](MASTER_IMPLEMENTATION_ROADMAP.md) — approved phase delivery sequence.
- [Phase execution companion](PHASE_EXECUTION.md) — phase-by-phase target work and implementation boundary.

## Remaining blueprint review work

The phase plans are first-pass engineering blueprints. Before declaring planning complete, perform a cross-document review to:
- Reconcile every proposed module/tree with the actual repository and avoid duplicate subsystem ownership.
- Convert remaining conceptual payloads into versioned schema drafts and positive/negative fixtures where the owning phase requires them.
- Resolve technology choices through ADRs only when evidence, platform compatibility, security and resource measurements justify a decision.
- Verify exact upstream/downstream dependencies, failure semantics, retention and migration requirements.
- Check every acceptance criterion is objectively measurable and has a corresponding test, benchmark or review artifact.
- Reconcile the Phase 3 plan with the latest collector implementation and its remaining timeout, permission-denial, resource and lifecycle gaps.

No source-code implementation or dependency installation is part of this review stage.

## Status semantics

- **Planning prepared:** documentation exists; it does not claim implementation.
- **Planning needs review:** important architecture, contract, dependency or acceptance gaps remain.
- **Implementation not started / partial / in progress / validated:** recorded only in `PHASE_STATUS.md` using repository evidence.

Do not mark a phase implemented or complete because its planning document exists. Before implementation begins, reconcile all plans with the canonical architecture, decision register, actual repository tree and selected dependency versions.