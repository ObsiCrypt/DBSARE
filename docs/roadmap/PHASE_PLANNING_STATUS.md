# Phase Planning Readiness — Phases 3–13

**Purpose:** Track completeness of the engineering blueprint separately from implementation status.  
**Authority for phase order and names:** repository root `plan.md`.  
**Current gate:** Documentation-only preparation. No application implementation or dependency installation. Owner decision baselines P4-OD-01–08 and the conservative Phase 5–13 policy baseline are ratified; technical evidence, ADRs, measurements and the shared preparation gate remain.

## Planning-only work boundary

The active preparation activity creates and revises Markdown documentation only: architecture, implementation plans, project trees, contracts, technology/dependency decisions, security, data lifecycle, test specifications, acceptance criteria and dependencies.

No application source code, database implementation, runtime feature, tool installation or implementation work is authorized during this preparation stage. Existing repository code is left unchanged.

## Phase planning register

| Phase | Approved name | Planning document | Blueprint status | Planning coverage | Implementation status (separate) |
|---:|---|---|---|---|---|
| 3 | Multi-platform telemetry | [Phase 3 plan](PHASE_3_MULTI_PLATFORM_TELEMETRY.md); [lifecycle/scheduling/hardening specification](PHASE_3_LIFECYCLE_SCHEDULING_AND_HARDENING.md); [Owner decision proposal](PHASE_3_OWNER_DECISION_PROPOSAL.md) | Detailed lifecycle, concurrency, cancellation, shutdown, time/identity, backpressure and P3-SM-001–020 test specification added; P3-OD-01–06 ratified by Owner on 2026-12-28; runtime evidence still open | Event v1, bounded collectors, SCM/systemd discovery, privacy and IPC ingestion implemented; remaining integration/failure/load/restart tests and Owner-approved performance thresholds are explicit | In progress; see [Phase Status](PHASE_STATUS.md) |
| 4 | Evidence and environment | [Phase 4 plan](PHASE_4_EVIDENCE_AND_ENVIRONMENT.md); [repository alignment/readiness](../evidence/PHASE_4_REPOSITORY_ALIGNMENT_AND_READINESS.md); [Owner decision proposal](../evidence/PHASE_4_OWNER_DECISION_PROPOSAL.md) | Repository-aligned source gap audit, ownership map, migration constraints, P4-SM-001–020 test mapping and P4-OD-01–08 Owner-ratified on 2026-12-28; technical measurements/ADR evidence and global preparation gate remain | Existing Evidence/SQLite/normalization/Brain/environment/correlation foundations inspected; no canonical Evidence/Environment/Correlation schemas or dedicated Phase 4 acceptance suite found; exact parser limits, retention durations, blob threshold and physical Audit topology remain unselected | Partial foundation |
| 5 | Security authority and execution | [Phase 5 plan](PHASE_5_SECURITY_AUTHORITY_AND_EXECUTION.md) | Owner-ratified security authority baseline; platform identity, crypto/Audit ADRs and execution fixtures remain | Actor/grant/proposal/decision/approval/execution/verification fields and P5-SM-001–020 specified; peer authentication, cryptographic proof, durable Audit topology and broker evidence remain | Partial policy foundation |
| 6 | Universal model integration | [Phase 6 plan](PHASE_6_UNIVERSAL_MODEL_INTEGRATION.md) | Owner-ratified provider-neutral/local-first baseline; provider/runtime selection and conformance evidence remain | Provider/model/runtime/adapter identity, capability proof, inference, stream, response and usage semantics specified; initial provider/runtime and conformance fixtures remain | Partial adapter foundation |
| 7 | Organization and agents | [Phase 7 plan](PHASE_7_ORGANIZATION_AND_AGENTS.md) | Owner-ratified Agent identity, structured-definition and privacy baseline; schemas and role catalogue remain | Agent definition, task, message and delegation fields specified; canonical schemas, initial roles and lifecycle/privacy fixtures remain | Not started |
| 8 | Model workforce | [Phase 8 plan](PHASE_8_MODEL_WORKFORCE.md) | Owner-ratified local-first routing, budget provenance and bounded resource-admission baseline; schemas and measured limits remain | Entity fields, deterministic routing, reservations, fairness, hardware admission, budget provenance, failure recovery and scheduler fixtures remain | Not started |
| 9 | Brain, Memory and reasoning | [Phase 9 plan](PHASE_9_BRAIN_MEMORY_AND_REASONING.md) | Owner-ratified private-by-default memory, structured-first retrieval and epistemic baseline; schemas/evaluation remain | Knowledge/memory/hypothesis fields, epistemic semantics, scope isolation, retrieval, lifecycle, deletion, evaluation and recovery are detailed | Partial foundation |
| 10 | Investigation and cyber intelligence | [Phase 10 plan](PHASE_10_INVESTIGATION_AND_CYBER_INTELLIGENCE.md) | Owner-ratified source trust, Phase 5 collection gate and report provenance baseline; source catalogue/schema remain | Case/evidence-request/timeline/hypothesis/finding fields, timestamp semantics, intelligence reliability, reproducible reports and recovery are detailed | Partial foundation |
| 11 | Dashboard and interfaces | [Phase 11 plan](PHASE_11_DASHBOARD_AND_INTERFACES.md) | Owner-ratified local-only/API-authority baseline; transport/framework and session integration ADRs remain | Core API domains, read/write semantics, event envelopes, session/browser security, freshness, UI workflows, CLI/voice parity and offline behavior are detailed | Partial placeholders |
| 12 | Controlled cyber lab | [Phase 12 plan](PHASE_12_CONTROLLED_CYBER_LAB.md) | Owner-ratified disposable-isolation/no-egress baseline; isolation ADR, scenarios and measured caps remain | Threat model, manifest fields, isolation decision criteria, lifecycle, egress verification, snapshots, emergency stop, resource caps and cleanup are detailed | Synthetic foundation only |
| 13 | PFE demonstration and hardening | [Phase 13 plan](PHASE_13_PFE_DEMONSTRATION_AND_HARDENING.md) | Owner-ratified evidence/provenance and risk-disclosure baseline; evaluator rubric and measured thresholds remain | Requirement-to-evidence chain, benchmark protocol, security residual-risk process, reliability recovery, release supply chain and demo gate are detailed | Not started |

## Initial cross-document audit

The first cross-phase review is recorded in [Phases 3–13 Blueprint Gap Audit](PHASES_3_13_BLUEPRINT_GAP_AUDIT.md). The initial lifecycle and data governance baselines are now recorded in the [State-Machine Register](../architecture/STATE_MACHINE_REGISTER.md) and [Data Lifecycle and Classification Matrix](../architecture/DATA_LIFECYCLE_AND_CLASSIFICATION.md); phase-level technical refinement, ADRs, measurement and acceptance evidence remain open; Owner policy baselines are recorded in the [Phases 5–13 Owner Decision Baseline](PHASES_5_13_OWNER_DECISION_BASELINE.md).

The audit found that the current documents are a useful first-pass blueprint but are not yet implementation-ready. Highest-priority remediation areas are:
- Canonical contract schemas, field semantics, limits, negative fixtures and compatibility rules.
- Repository-aligned target tree and subsystem ownership.
- Durable audit lifecycle shared by Phases 1, 4 and 5.
- Explicit state machines for Agent/task/assignment/investigation/approval/lab lifecycles.
- Measurable acceptance criteria mapped to tests, benchmarks and evidence artifacts.
- Phase 3 branch-reference reconciliation and remaining collector lifecycle/integration tests.

## Planning completeness criteria

A phase blueprint is considered prepared only when it defines:
- Goal, scope, explicit exclusions and dependencies.
- Component responsibilities and authoritative Rust/Python ownership.
- Repository-aligned logical project tree and module boundaries.
- Data contracts, interfaces and lifecycle.
- Candidate technologies/dependencies with rationale and unresolved decisions.
- Security, privacy, trust boundaries and failure behavior.
- Unit, contract, integration, security, platform and end-to-end test plan as applicable.
- Measurable acceptance criteria with test/evidence traceability and handoff conditions.

## Shared engineering references

- [Contract register](../architecture/CONTRACT_REGISTER.md) — confirmed schemas and planned contract families.
- [Canonical Contract Specifications — Phases 4–7](../architecture/CANONICAL_CONTRACT_SPECIFICATIONS_P4_P7.md) — field-level Markdown drafts for the first high-risk domain contracts.
- [Canonical Contract Specifications — Phases 8–13](../architecture/CANONICAL_CONTRACT_SPECIFICATIONS_P8_P13.md) — field-level drafts for workforce, memory/reasoning, investigation, interfaces, lab and PFE/release domains.
- [Phase 5 Security Lifecycle and Transition Specification](../security/PHASE_5_SECURITY_STATE_TRANSITIONS.md) — authoritative Phase 5 grant, proposal, approval, broker, verification and audit transition tables.
- [Phase 4 Evidence and Environment Lifecycle Specification](../evidence/PHASE_4_EVIDENCE_STATE_TRANSITIONS.md) — authoritative Phase 4 ingestion, derivation, entity, correlation, export and retention/deletion transitions.
- [Repository target tree](../architecture/REPOSITORY_TARGET_TREE.md) — verified current modules and proposed target boundaries.
- [State-machine register](../architecture/STATE_MACHINE_REGISTER.md) — cross-phase lifecycle design baseline.
- [Data lifecycle and classification](../architecture/DATA_LIFECYCLE_AND_CLASSIFICATION.md) — cross-phase data handling baseline.
- [Security traceability matrix](../security/SECURITY_TRACEABILITY_MATRIX.md) — threat/control/verification mapping.
- [Acceptance traceability matrix](../testing/ACCEPTANCE_TRACEABILITY_MATRIX.md) — phase exit requirements and expected evidence.
- [Phases 6–7 Deterministic Test Specification](../testing/PHASES_6_7_DETERMINISTIC_TEST_SPECIFICATION.md) — planned model adapter, capability, Agent, task, privacy and authority tests.
- [Phases 8–13 Deterministic Test Specification](../testing/PHASES_8_13_DETERMINISTIC_TEST_SPECIFICATION.md) — planned scenario-level tests and expected outcomes for the later phases.
- [Cross-phase contracts](PHASES_3_13_CROSS_PHASE_CONTRACTS.md) — contract producers/consumers, Rust/Python ownership, trust boundaries, integration order and compatibility.
- [Phases 5–13 Owner Decision Baseline](PHASES_5_13_OWNER_DECISION_BASELINE.md) — ratified conservative security, provider, organization, workforce, memory, investigation, interface, lab and PFE policy defaults.
- [Technology and dependency plan](PHASES_3_13_TECHNOLOGY_AND_DEPENDENCY_PLAN.md) — approved language allocation, candidate technology matrix, dependency selection gates, hardware constraints and open ADRs.
- [Master implementation roadmap](MASTER_IMPLEMENTATION_ROADMAP.md) — approved phase delivery sequence.
- [Phase execution companion](PHASE_EXECUTION.md) — phase-by-phase target work and implementation boundary.
- [Documentation index](../README.md) — navigation across canonical project documentation.

## Next review sequence

1. Reconcile the actual repository tree with every proposed module and identify existing code to preserve.
2. Define the shared contract register and audit event lifecycle.
3. Convert Phase 4–13 field specifications into canonical schemas with named positive/negative/boundary/compatibility fixtures.
4. Complete phase-level state machines, failure semantics and data lifecycle.
5. Finalize Phase 12 isolation technology comparison and Phase 13 Owner-approved benchmark/PFE acceptance thresholds.
6. Refine the initial [Security Traceability Matrix](../security/SECURITY_TRACEABILITY_MATRIX.md) into phase-specific threat models and named tests.
7. Refine the initial [Acceptance Traceability Matrix](../testing/ACCEPTANCE_TRACEABILITY_MATRIX.md) with exact test IDs, numeric thresholds and artifact locations.
8. Reconcile phase dependencies, technology decisions, documentation links and status semantics.
9. Re-review each phase plan against the canonical architecture and accepted ADRs.

No source-code implementation or dependency installation is part of this review stage.

## Status semantics

- **Planning prepared:** documentation satisfies the completeness criteria; it does not claim implementation.
- **Planning needs remediation:** important architecture, contract, dependency, test or acceptance gaps remain.
- **Implementation not started / partial / in progress / validated:** recorded only in `PHASE_STATUS.md` using repository evidence.

Do not mark a phase implemented or complete because its planning document exists. Before implementation begins, reconcile all plans with the canonical architecture, decision register, actual repository tree and selected dependency versions.
