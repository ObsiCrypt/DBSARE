# DBSARE Documentation Index

This directory contains the canonical architecture, phase plans, engineering specifications and project review records.

## Authority

- [Master Architecture](MASTER_ARCHITECTURE.md) — target system architecture.
- [Master Plan](../plan.md) — authoritative phase sequence, execution rules and current preparation gate.
- [Architectural Decision Register](architecture/DECISION_REGISTER.md) — accepted decisions and unresolved observations.
- [Master Phase Status](roadmap/PHASE_STATUS.md) — implementation status based on repository evidence.
- [Phase Planning Readiness](roadmap/PHASE_PLANNING_STATUS.md) — blueprint preparation status, separate from implementation.

## Phases 3–13 planning

- [Phase 3 — Multi-platform Telemetry](roadmap/PHASE_3_MULTI_PLATFORM_TELEMETRY.md)
- [Phase 4 — Evidence and Environment](roadmap/PHASE_4_EVIDENCE_AND_ENVIRONMENT.md)
- [Phase 5 — Security Authority and Execution](roadmap/PHASE_5_SECURITY_AUTHORITY_AND_EXECUTION.md)
- [Phase 6 — Universal Model Integration](roadmap/PHASE_6_UNIVERSAL_MODEL_INTEGRATION.md)
- [Phase 7 — Organization and Agents](roadmap/PHASE_7_ORGANIZATION_AND_AGENTS.md)
- [Phase 8 — Model Workforce](roadmap/PHASE_8_MODEL_WORKFORCE.md)
- [Phase 9 — Brain, Memory and Reasoning](roadmap/PHASE_9_BRAIN_MEMORY_AND_REASONING.md)
- [Phase 10 — Investigation and Cyber Intelligence](roadmap/PHASE_10_INVESTIGATION_AND_CYBER_INTELLIGENCE.md)
- [Phase 11 — Dashboard and Interfaces](roadmap/PHASE_11_DASHBOARD_AND_INTERFACES.md)
- [Phase 12 — Controlled Cyber Lab](roadmap/PHASE_12_CONTROLLED_CYBER_LAB.md)
- [Phase 13 — PFE Demonstration and Hardening](roadmap/PHASE_13_PFE_DEMONSTRATION_AND_HARDENING.md)

## Shared engineering plans

- [Cross-phase Contracts](roadmap/PHASES_3_13_CROSS_PHASE_CONTRACTS.md)
- [Technology and Dependency Plan](roadmap/PHASES_3_13_TECHNOLOGY_AND_DEPENDENCY_PLAN.md)
- [Master Implementation Roadmap](roadmap/MASTER_IMPLEMENTATION_ROADMAP.md)
- [Phase Execution Companion](roadmap/PHASE_EXECUTION.md)
- [Blueprint Gap Audit](roadmap/PHASES_3_13_BLUEPRINT_GAP_AUDIT.md)
- [Phases 5–13 Owner Decision Baseline](roadmap/PHASES_5_13_OWNER_DECISION_BASELINE.md) — Owner-ratified conservative security, provider, organization, workforce, memory, investigation, interface, lab and PFE policies.

## Architecture domains

- [Platform architecture](architecture/MULTI_PLATFORM_ARCHITECTURE.md)
- [Rust/Python boundaries](architecture/RUST_PYTHON_BOUNDARIES.md)
- [Cross-language contracts](architecture/CROSS_LANGUAGE_CONTRACTS.md)
- [Contract register](architecture/CONTRACT_REGISTER.md) — existing schema inventory and planned cross-phase contracts.
- [Canonical Contract Specifications — Phases 4–7](architecture/CANONICAL_CONTRACT_SPECIFICATIONS_P4_P7.md) — field-level Markdown contract drafts for Evidence, Security, Models and Agents.
- [Canonical Contract Specifications — Phases 8–13](architecture/CANONICAL_CONTRACT_SPECIFICATIONS_P8_P13.md) — field-level drafts for workforce, memory/reasoning, investigation, interfaces, lab and PFE/release.
- [Repository target tree](architecture/REPOSITORY_TARGET_TREE.md) — verified current paths mapped to proposed phase boundaries.
- [State-machine register](architecture/STATE_MACHINE_REGISTER.md) — lifecycle states, transition constraints and required tests.
- [Data lifecycle and classification](architecture/DATA_LIFECYCLE_AND_CLASSIFICATION.md) — classification, processing, retention, export and deletion rules.
- [Organization architecture](organization/ORGANIZATION_ARCHITECTURE.md)
- [Universal model architecture](models/UNIVERSAL_MODEL_ARCHITECTURE.md)
- [Model groups and assignments](models/MODEL_GROUPS_AND_ASSIGNMENTS.md)
- [Phase 4 Evidence and Environment Lifecycle](evidence/PHASE_4_EVIDENCE_STATE_TRANSITIONS.md) — ingestion, normalization, entity resolution, correlation, export and retention/deletion transitions.
- [Phase 4 Repository Alignment and Readiness](evidence/PHASE_4_REPOSITORY_ALIGNMENT_AND_READINESS.md) — source-level gap audit, migration constraints, P4 test mapping, execution sequence and Owner decisions.
- [Phase 5 Security Lifecycle and Transitions](security/PHASE_5_SECURITY_STATE_TRANSITIONS.md) — grant, proposal, approval, broker, verification and audit transitions.
- [Security architecture](security/SECURITY_ARCHITECTURE.md)
- [Dashboard architecture](dashboard/WORKFORCE_DASHBOARD.md)
- [Testing strategy](testing/CROSS_LANGUAGE_TESTING.md)
- [Acceptance traceability matrix](testing/ACCEPTANCE_TRACEABILITY_MATRIX.md) — planned verification requirements and expected evidence for every phase.
- [Phases 6–7 Deterministic Test Specification](testing/PHASES_6_7_DETERMINISTIC_TEST_SPECIFICATION.md) — named model integration and Agent lifecycle tests.
- [Phases 8–13 Deterministic Test Specification](testing/PHASES_8_13_DETERMINISTIC_TEST_SPECIFICATION.md) — named workforce, memory, investigation, interface, lab and PFE tests.
- [Phases 8–13 Deterministic Test Specification](testing/PHASES_8_13_DETERMINISTIC_TEST_SPECIFICATION.md) — planned deterministic scenario tests, expected outcomes and acceptance mapping.
- [Security traceability matrix](security/SECURITY_TRACEABILITY_MATRIX.md) — threat-to-control-to-test mapping.

Planning documents describe intended work; they do not establish implementation or validation. Only repository code and reproducible evidence can change implementation status.


## Phase 4 decision and readiness documents

- [Phase 4 Repository Alignment and Implementation Readiness](evidence/PHASE_4_REPOSITORY_ALIGNMENT_AND_READINESS.md) — verified source gaps, ownership, migration constraints, test mapping and post-gate sequence.
- [Phase 4 Owner Decision Proposal](evidence/PHASE_4_OWNER_DECISION_PROPOSAL.md) — Owner-ratified decisions P4-OD-01–08, conservative policy baselines and remaining technical closure evidence.


## Phases 5–13 Owner decisions

- [Phases 5–13 Owner Decision Baseline](roadmap/PHASES_5_13_OWNER_DECISION_BASELINE.md) — ratified conservative policy defaults and explicit remaining engineering/evaluator evidence.

## Phase 3 lifecycle and hardening

- [Phase 3 Collector Lifecycle, Scheduling and Hardening](roadmap/PHASE_3_LIFECYCLE_SCHEDULING_AND_HARDENING.md) — detailed lifecycle, cancellation, deadlines, capability semantics, backpressure, platform failure-injection strategy, P3-SM-001–020 and closure checklist.


- [Phase 3 Owner Decision Proposal](roadmap/PHASE_3_OWNER_DECISION_PROPOSAL.md) — conservative recommendations and explicit closure conditions for scheduling, concurrency, lifecycle budgets, performance thresholds, host identity and SCM denial testing.
