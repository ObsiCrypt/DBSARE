# DBSARE Contract Register

**Status:** Inventory plus Phase 4–13 field-level draft specifications — cross-phase review in progress  
**Authority:** `plan.md`, `docs/MASTER_ARCHITECTURE.md`, accepted ADRs  
**Purpose:** Identify each shared contract, its current evidence, semantic owner, producers/consumers and remaining specification work. This register does not claim that conceptual entries are implemented schemas.

## 1. Status definitions

- **Implemented schema:** A versioned schema file exists in the repository. Its production completeness still depends on tests and lifecycle coverage.
- **Conceptual document:** A Markdown description exists, but no canonical versioned schema has been confirmed.
- **Planned:** The contract is required by the target architecture but has not yet been specified as a canonical schema.
- **Decision pending:** The contract's semantics depend on an unresolved architecture/security decision.

## 2. Confirmed shared schemas

| Contract | Canonical path | Current status | Producer → consumer | Semantic owner | Remaining work |
|---|---|---|---|---|---|
| Telemetry Event v1 | `schemas/v1/telemetry-event.schema.json` | Implemented schema; Phase 3 CI evidence recorded | Rust collectors → Python ingestion | Phase 3 telemetry | Confirm schema fixtures cover every event/capability state, size limits, unknown-version behavior and compatibility policy. |
| Audit Event v1 | `schemas/v1/audit-event.schema.json` | Implemented envelope schema; logical separation and fail-closed protected-action baseline ratified | Core/policy/broker/services → audit persistence and review | Audit domain; physical writer/store ADR spans Phases 1, 4 and 5 | Specify authenticated actor binding, event category, target/result semantics, sensitive-field policy, append-only/integrity mechanism, durability, retention, backup/restore and failure evidence. |
| Error v1 | `schemas/v1/error.schema.json` | Implemented schema | Rust/Python components → callers and diagnostics | Shared foundation | Map error codes to retryability, safe public messages, correlation and platform-specific detail policy. |
| Health v1 | `schemas/v1/health.schema.json` | Implemented schema | Runtime components → Core/dashboard/diagnostics | Shared foundation | Define readiness semantics, stale health behavior and component capability reporting. |

The presence of a schema file does not by itself prove that every producer/consumer validates it or that persistence, authorization and operational lifecycle are complete.

## 3. Conceptual contracts requiring canonical schemas

| Contract family | Existing documentation/evidence | Producer → consumer | Owning phase | Required next specification |
|---|---|---|---:|---|
| Evidence Record / Evidence Reference | `docs/evidence/EVIDENCE_SCHEMA.md`; [Phase 4 repository readiness](../evidence/PHASE_4_REPOSITORY_ALIGNMENT_AND_READINESS.md); Phase 4 plan | Ingestion/provenance → Environment, Brain, Investigation | 4 | Field-level Markdown contract exists; canonical JSON Schema, compatibility fixtures, exact payload limits and integrity ADR remain open. |
| Environment Entity / Relationship | `docs/architecture/DATA_CONTRACTS.md`; Phase 4 plan | Normalizer/correlation → Brain, Investigation, Dashboard | 4 | Entity identity, typed edges, temporal validity, merge/split and evidence references. |
| Action Proposal / Policy Decision | Phase 5 plan and security architecture | Core/Agent request → Policy and Rust broker | 5 | Actor, target, operation, typed parameters, scope, policy version, decision reason, expiry, idempotency and fail-closed states. |
| Approval Request / Receipt | Phase 5 plan | Approval service → Rust broker | 5 | Exact action binding, canonicalization, requester, approver, nonce, expiry, integrity/signature, key lifecycle and replay handling. |
| Execution Result / Verification Result | Phase 5 plan | Rust broker/observation adapter → Core, Audit, Investigation | 5 | Operation ID, actual target, bounded output, status, postcondition evidence, partial/unknown state and audit correlation. |
| Provider / Model / Runtime / Capability | Phase 6 plan | Provider adapters/registry → Agent runtime and workforce | 6 | Stable identities, endpoint/artifact version, capability proof state, data policy, health and compatibility. |
| Inference Request / Stream / Response / Usage | Phase 6 plan | Agent/Core → model adapter → Agent/Core | 6 | Streaming order, cancellation, deadlines, modality, tool proposal, finish reason, usage provenance and normalized errors. |
| Agent Definition / Identity | Phase 7 plan; Organization Architecture | Owner/configuration → Organization Registry and Agent Runtime | 7 | Versioned structured config, stable identity, role, scope references, lifecycle and activation/rollback. |
| Task / Message / Delegation | Phase 7 plan | Owner/CEO/Agent → task and messaging runtime | 7 | Parent-child lineage, idempotency, sender/recipient, privacy scope, deadline, cancellation and non-expanding permissions. |
| Model Group / Assignment / Routing Decision | Phase 8 plan; Model Groups architecture | Owner/workforce manager → scheduler/router | 8 | Deterministic precedence, constraints, selected candidate, reason, override, queue/reservation and fallback history. |
| Resource Snapshot / Budget / Usage Ledger | Phase 8 plan; Rust telemetry | Rust monitors/provider adapters → scheduler/dashboard | 8 | Units, freshness, source, CPU/RAM/GPU/VRAM availability, token/cost provenance, limits and reconciliation. |
| Knowledge Assertion / Memory Item / Hypothesis | Phase 9 plan; Brain/Memory/Reasoning docs | Evidence/Brain/Reasoning → context and Investigation | 9 | Evidence lineage, confidence type, conflict/staleness, memory scope, retention, expiry and deletion. |
| Investigation / Timeline / Finding / Report | Phase 10 plan | Investigation engine → Dashboard, Lab and PFE | 10 | State machine, event ordering, source attribution, evidence snapshot, report version and reproducibility. |
| Core API / UI Event | Phase 11 plan | Python Core → GUI, CLI, Voice | 11 | Authentication, authorization, request/response, pagination, event replay, session lifecycle and rate limits. |
| Lab Scenario / Run / Result | Phase 12 plan | Scenario registry/orchestrator → evaluator and DBSARE adapters | 12 | Manifest, image digest, topology, resource caps, allowed actions, ground truth, reset and emergency stop. |
| Benchmark / Security Finding / Release Evidence | Phase 13 plan | CI/evaluation/security review → PFE and release package | 13 | Commit/environment binding, method, threshold, raw artifact, severity, disposition, checksum and reproducibility. |

## 4. Canonical field specifications — Phases 4–13

The first consolidated field-level draft is maintained in [Canonical Contract Specifications — Phases 4–7](CANONICAL_CONTRACT_SPECIFICATIONS_P4_P7.md). It covers Evidence, Environment Entity/Relationship, Phase 5 identity/grant/action/approval/execution, Phase 6 provider/model/runtime/inference/usage, and Phase 7 Agent/task/message/delegation contracts.

The extension is maintained in [Canonical Contract Specifications — Phases 8–13](CANONICAL_CONTRACT_SPECIFICATIONS_P8_P13.md). It covers Model Group/Assignment/Routing/Reservation/Usage, Knowledge/Memory/Hypothesis, Investigation/Timeline/Finding/Report, Core API/Session/UI Event, Lab Scenario/Run/Artifact, and PFE/Benchmark/Security Finding/Release Evidence.

Both documents are Markdown field specifications, not generated schemas or implementation. Required/optional/null/prohibited semantics, limits, enums, compatibility fixtures and acceptance evidence must be frozen per contract before implementation. The conservative policy baselines are recorded in [Phases 5–13 Owner Decision Baseline](../roadmap/PHASES_5_13_OWNER_DECISION_BASELINE.md).

## 5. Audit contract ownership and lifecycle

The existing Audit Event v1 JSON Schema is a useful shared envelope, but the target system still needs an explicit lifecycle specification.

Required design decisions:
1. Identify the authoritative audit writer for each event class: Core workflow, policy service, Rust broker, provider adapter, Agent runtime, lab orchestrator or release evaluator.
2. Define whether events are synchronously committed before/after a protected action and what happens if audit persistence is unavailable.
3. Define append-only semantics, integrity verification, tamper evidence and trusted timestamp assumptions.
4. Define actor identity references without treating caller-supplied strings as authenticated identity.
5. Define retention, export, access controls, redaction and deletion exceptions.
6. Define correlation across request, approval, execution, verification and investigation.
7. Define backup, restore, migration and audit-chain verification tests.

**Important:** A schema-valid audit envelope is not proof of authenticated actor identity, durable persistence, append-only storage or tamper resistance. These properties must be specified and tested separately. The Owner-ratified Phase 4 and Phase 5–13 baselines require logical separation of Audit from Evidence and fail-closed behavior for protected actions when required audit durability is unavailable. The physical writer/store, append-only mechanism, backup/restore and numeric retention schedule remain cross-phase technical/policy artifacts requiring an ADR and evidence.

## 6. Mandatory contract specification template

Every canonical contract must document:

- Stable contract name, version and canonical path.
- Semantic owner and code owner.
- Producers and consumers, including trust boundary.
- Required, optional, nullable and prohibited fields.
- Identifier format, timestamp/timezone semantics and units.
- Maximum payload, string, collection and nesting sizes.
- Enumerated states and failure/error semantics.
- Authentication, authorization, data classification and secret-handling rules.
- Idempotency, ordering, retry, cancellation and timeout semantics where relevant.
- Positive, negative, boundary and compatibility fixtures.
- Migration, deprecation and unknown-version behavior.
- Unit/contract/integration tests and their CI evidence.

## 7. Immediate specification order

1. Audit Event lifecycle and actor identity (cross-cutting prerequisite for Phase 5).
2. Evidence Record and Environment Entity/Relationship schemas (Phase 4).
3. Action Proposal, Policy Decision, Approval Receipt and Execution/Verification contracts (Phase 5).
4. Model registry and inference request/stream/response contracts (Phase 6).
5. Agent/task/delegation schemas (Phase 7).
6. Refine and freeze Model Group/Assignment/Routing/Reservation/Usage schemas and scheduler fixtures (Phase 8).
7. Freeze Knowledge/Relationship/Assertion/Memory/Hypothesis schemas and evaluation fixtures (Phase 9).
8. Freeze Case/Timeline/Finding/Evidence Request/Intelligence/Report schemas (Phase 10).
9. Freeze API/Session/UI Event contracts and transport conformance fixtures (Phase 11).
10. Freeze Lab Manifest/Run/Artifact schemas and isolation/cleanup fixtures (Phase 12).
11. Freeze Requirement Evidence/Benchmark/Security Finding/Release schemas and reproducibility fixtures (Phase 13).

No source-code implementation or schema-file generation is part of this register's current documentation-only preparation stage.
