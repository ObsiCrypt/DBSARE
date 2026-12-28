# Phases 3–13 — Engineering Blueprint Gap Audit

**Review state:** Initial cross-document audit — remediation required  
**Scope:** Documentation and planning consistency only  
**Branch reviewed:** `phase-4/evidence-environment`  
**Authority:** `plan.md`, `docs/MASTER_ARCHITECTURE.md`, accepted ADRs, phase plans and `PHASE_STATUS.md`

## 1. Executive result

The repository contains a first-pass plan for every phase from 3 through 13, plus a shared cross-phase contract plan and a technology/dependency plan. This is a substantial planning baseline, but it is **not yet a complete implementation-ready engineering specification**.

The principal remaining work is not to add more high-level descriptions. It is to turn the current conceptual designs into mutually consistent, testable specifications: concrete schema drafts, state machines, API/interface contracts, exact limits and failure semantics, repository-aligned module boundaries, measurable acceptance thresholds, and traceability from requirements to tests.

No source-code implementation is authorized or performed as part of this audit.

## 2. Cross-repository findings

| ID | Severity | Finding | Required documentation remediation |
|---|---|---|---|
| X-01 | Critical | The earlier root-plan wording authorized immediate implementation, while the current owner instruction limits the active stage to Markdown preparation. | Root `plan.md` now explicitly defines the Phase 3–13 documentation-only preparation gate and prohibits implementation changes until it is closed. |
| X-02 | High | Phase 3 plan names `phase-3/multi-platform-telemetry` as its branch, but the branch reviewed is `phase-4/evidence-environment`. | Treat the phase-plan branch value as historical until verified; remove or qualify branch pointers that are not the current working branch. Do not infer branch ancestry from a status label. |
| X-03 | High | A versioned Audit Event v1 envelope already exists at `schemas/v1/audit-event.schema.json`, but it does not by itself define authenticated identity, durable persistence, append-only/tamper-evidence guarantees, retention or failure behavior across Phases 1, 4 and 5. | Preserve the existing schema; specify its lifecycle, authoritative writers, actor identity binding, storage owner, append-only/integrity model, correlation, retention, access, export, failure behavior and recovery in the [Contract Register](../architecture/CONTRACT_REGISTER.md). |
| X-04 | High | Cross-phase contract tables are useful inventories, but most domain contract families are not yet backed by concrete schema drafts, field tables, negative fixtures and compatibility rules. Existing telemetry, audit, error and health schema files must be reused and reviewed rather than duplicated. | Maintain the [Contract Register](../architecture/CONTRACT_REGISTER.md), identify existing canonical schemas, and specify missing domain contracts with owner, version, producer/consumer, field semantics, limits, error states and fixture/test mapping. |
| X-05 | High | Proposed phase project trees are logical sketches and have not been reconciled against the actual repository tree and existing modules. | Maintain [Repository-Aligned Target Tree](../architecture/REPOSITORY_TARGET_TREE.md). The initial mapping now covers the confirmed Core, Evidence, Brain/Memory/Reasoning, Policy/Audit, Investigation, LLM, IPC, CLI, Rust workspace and schema paths. Full package/test inventory and compatibility migration details remain open. |
| X-06 | Medium | Acceptance criteria are mostly qualitative checkboxes; several have no numeric threshold, test ID or named evidence artifact. | Add requirement IDs and a verification matrix mapping each criterion to a deterministic test, benchmark, review artifact or accepted limitation. Numeric thresholds must be justified and recorded, not invented. |
| X-07 | Medium | Technology candidates are listed, but selected versions and adoption status are intentionally deferred. | Preserve candidate-vs-approved distinction. For each eventual selection record license, maintenance, platform support, security, resource impact, version pin, fallback and replacement plan in an ADR or dependency record. |
| X-08 | Medium | Phase dependency and parallelism rules need a single machine-reviewable register; some phase documents refer to broad prerequisites without identifying the exact contract or handoff artifact. | Add dependency IDs and explicit entry/exit artifacts, including which work can proceed in parallel without destabilizing shared contracts. |

## 3. Phase-by-phase gap register

### Phase 3 — Multi-platform telemetry

**Existing coverage:** Telemetry Event v1, data minimization, bounded host/process/network collection, Windows SCM and Linux systemd discovery, IPC acknowledgement, Python ingestion, platform tests and open exit criteria are documented.

**Remaining work:**
- The [Phase 3 Collector Lifecycle, Scheduling and Hardening Specification](PHASE_3_LIFECYCLE_SCHEDULING_AND_HARDENING.md) now defines collector ownership/concurrency, on-demand scheduling pending cadence approval, lifecycle states, cancellation/deadline/shutdown semantics, UTC versus monotonic time, privacy-safe identity, capability semantics, backpressure, D-Bus/SCM failure-injection design, and P3-SM-001–020. The [Phase 3 Owner Decision Proposal](PHASE_3_OWNER_DECISION_PROPOSAL.md) records P3-OD-01–06 as Owner-ratified on 2026-12-28; runtime acceptance and measured thresholds remain open.
- Implement and execute P3-SM-001–020; current source and tests do not yet demonstrate all scheduling, cancellation, live/isolated timeout, permission-denial, restart and shutdown cases.
- Measure CPU, memory, latency and recovery on Windows/Linux; Owner-approved numeric acceptance thresholds remain open.
- Reconcile the historical Phase 3 branch and CI branch filters with the final candidate commit, then attach reproducible workflow evidence.
- Preserve the v1 privacy baseline; no persistent host fingerprint or additional sensitive telemetry fields are approved.

### Phase 4 — Evidence and environment

**Existing coverage:** The plan includes field-level Evidence/Provenance/Entity/Relationship/Correlation drafts, lifecycle transitions, failure/recovery semantics and P4-SM-001–020 planned scenarios. The [Phase 4 Repository Alignment and Implementation Readiness](../evidence/PHASE_4_REPOSITORY_ALIGNMENT_AND_READINESS.md) now reconciles these designs against the actual branch source and tests, maps each scenario to target test areas, records migration constraints and defines the recommended post-gate implementation sequence.

**Remaining work:**
- Implement the ratified P4-OD-01–08 baselines through versioned contracts and ADRs. Numeric parser limits, retention durations, blob threshold and physical Audit writer/store topology remain unselected pending measurement or explicit cross-phase technical resolution; do not treat these as pending Owner ratification.
- Convert the Markdown field drafts into canonical versioned Evidence, Provenance, Environment Entity/Relationship and Correlation Result schemas with compatibility rules and positive/negative/boundary fixtures.
- Implement immutable raw evidence, bounded ingestion, provenance/integrity atomic persistence, source-scoped idempotency and quarantine only after the global preparation gate closes.
- Implement versioned normalization, evidence-backed entity/relationship revisions, reversible merge/split and deterministic persisted correlation.
- Implement migration, backup/restore, export/redaction, retention/deletion dependency tracking and independent verification.
- Add and execute the P4-SM-001–020 suite plus Windows/Linux failure-injection and regression evidence.
- Coordinate durable Audit ownership with Phases 1 and 5; the Evidence repository must not silently become the Audit store.

### Phase 5 — Security authority and execution

**Existing coverage:** The plan now details human/Agent/service/OS identity separation, capability grants, policy evaluation order, exact-action approval binding and cryptographic ADR options, Rust broker behavior, initial read-only operation scope, independent verification, audit failure semantics and crash recovery.

**Remaining work:**
- Specify actor/service identity claims and how the broker authenticates the IPC peer beyond caller-supplied IDs.
- The Phase 4–7 field-level Markdown draft now defines Actor Identity, Permission Grant, Action Proposal, Policy Decision, Approval Request/Receipt and Execution/Verification fields. Remaining: authenticate the broker peer, choose cryptographic/key lifecycle design through ADR, define the first read-only operation catalogue and parameter limits, and add adversarial fixture IDs.
- Specify approval canonicalization, nonce/replay handling, signing/MAC choice, key custody, rotation and recovery as an explicit ADR decision.
- Define the initial observe-only operation catalogue, parameter schemas, target binding and prohibited operation classes.
- A phase-owned transition specification now defines grant, proposal, approval, broker, verification and audit boundaries, including crash/recovery semantics and planned test IDs P5-SM-001–020. Remaining: validate platform peer authentication design, settle crypto/audit ADRs, define per-operation limits and execute the mapped tests.
- Define independent postcondition evidence sources and what happens when verification is inconclusive.
- Add a threat-to-control-to-test traceability matrix and platform-specific privilege/identity model.

### Phase 6 — Universal model integration

**Existing coverage:** The plan now details Provider/Model/Runtime/Adapter/Capability Proof fields, inference/stream/result contracts, capability validation lifecycle, adapter conformance, context/cancellation semantics, secret governance and recovery.

**Remaining work:**
- The Phase 4–7 field-level Markdown draft now defines Provider/Model/Runtime/Adapter identities, Capability Proof, Inference Request, Stream, Response and Usage semantics. Remaining: choose initial runtime/provider, define native extension policy, specify exact context accounting and add reusable adapter conformance fixtures.
- Specify capability states such as declared, discovered, tested, unsupported and degraded; define when a capability expires or must be retested.
- Define model identity/version/artifact digest and endpoint identity semantics.
- Specify context-window accounting, truncation policy, structured-output guarantees and streaming cancellation behavior.
- Define adapter conformance levels and a reusable contract-test suite.
- Apply the ratified provider-neutral/local-first policy; record the initial local runtime and first cloud provider only after compatibility, data-policy and target-hardware evidence. Do not claim a universal compatibility promise.
- Define secret-reference lifecycle, provider data-classification matrix and exact cost/usage provenance states.

### Phase 7 — Organization and agents

**Existing coverage:** The plan now details structured Agent Definition fields, identity/configuration revisions, Task/Message/Delegation contracts, task lifecycle, Single/Multi/Hybrid semantics, context privacy and crash recovery.

**Remaining work:**
- The Phase 4–7 field-level Markdown draft now defines Agent Definition, Task, Message and Delegation fields. The Owner-ratified baseline selects structured JSON as runtime authority alongside human-readable `AGENT.md`, stable Agent identity, Owner-controlled lifecycle and task-scoped context. Remaining: canonical schemas, initial role catalogue and lifecycle/privacy/duplicate-delivery fixtures.
- Specify Agent lifecycle transitions, approval points, configuration activation/rollback and stale-version behavior.
- Define task, message, delegation and parent-child scope-inheritance schemas.
- Specify direct-chat privacy, shared context grants, retention and audit visibility.
- Define cancellation, retries, duplicate delivery, task recovery and dead-letter behavior.
- Specify CEO replacement and single-model mode behavior without changing Agent identity or granting authority.
- Define tool capability requests separately from actual Phase 5 grants.

### Phase 8 — Model workforce

**Existing coverage:** The phase plan now includes field inventories for Model Group, Assignment, Routing Decision, Resource Reservation and Usage Ledger; deterministic routing steps; scheduler fairness/overload behavior; resource admission; budget semantics; failure recovery and the Owner-ratified local-first/budget/resource-admission baseline. Measured limits, exact schemas and algorithm/test IDs remain.

**Remaining work:**
- Expand the concise plan into a full component and lifecycle specification.
- Define Model Group, Assignment, Routing Policy, Reservation, Queue Item and Usage Ledger schemas.
- Make assignment precedence deterministic, including ties, disabled models, unavailable groups and owner overrides.
- Specify scheduler fairness, queue bounds, priorities, concurrency, cancellation, starvation prevention and resource reservation/release.
- Define CPU/RAM/GPU/VRAM admission behavior for unknown or stale telemetry and for shared model instances.
- Define budget enforcement across provider/model/Agent/department/system scopes, including unknown prices and provider-reported usage.
- Specify fallback limits and ensure fallback cannot cross data-classification, provider allowlist or policy boundaries.

### Phase 9 — Brain, Memory and reasoning

**Existing coverage:** The phase plan now includes Knowledge Entity/Relationship/Assertion, Memory Item and Hypothesis field inventories; epistemic/confidence semantics; scope isolation; bounded retrieval; promotion/deletion lifecycle; evaluation metrics; failure recovery and the Owner-ratified private-by-default/structured-first/epistemic baseline. Canonical schemas and evaluation fixtures remain.

**Remaining work:**
- Define canonical entity, relation, knowledge assertion, memory item, hypothesis and reasoning-summary schemas.
- Specify source-evidence linkage and how conflicting, stale or superseded observations are represented.
- Define memory classes, scope, access policy, expiry, retention, deletion and cross-Agent isolation.
- Specify retrieval ranking, context budget, provenance display and deterministic handling of duplicate memories.
- Define confidence semantics and distinguish calibrated probability from heuristic confidence or model-reported certainty.
- Add evaluation datasets, scoring methodology, hallucination/unsupported-claim checks and reproducibility criteria.
- Map ownership and persistence to the actual Brain/Memory/Reasoning modules.

### Phase 10 — Investigation and cyber intelligence

**Existing coverage:** The plan now details Case, Timeline Event, Hypothesis, Finding and Evidence Request fields; source-time semantics; intelligence adapter/reliability contracts; reproducible report inputs; failure recovery and additional acceptance requirements.

**Remaining work:**
- Define a complete investigation state machine with legal transitions, terminal states, reopen rules and concurrency behavior.
- Specify Case, Timeline Event, Hypothesis, Evidence Request, Intelligence Finding and Report schemas.
- Define source reliability, timestamp normalization, attribution and confidence semantics for external intelligence.
- Specify bounded collection requests and Phase 5 approval behavior for any operation that changes system state.
- Define reproducible report generation, versioned rules, source citations and evidence snapshots.
- Add abuse cases for malicious imported intelligence, prompt injection, stale indicators and conflicting sources.
- Map the proposed workflow to current investigation/planner foundations and identify migration gaps.

### Phase 11 — Dashboard and interfaces

**Existing coverage:** The plan now details Core API domains, read/write/idempotency semantics, event envelope and reconnect behavior, session/local exposure security, metric freshness/provenance, required workflows, CLI/voice parity, accessibility/offline behavior and failure recovery.

**Remaining work:**
- Define the Core API surface and versioned request/response/event contracts before selecting a GUI framework.
- Specify authentication/session lifecycle, CSRF/origin protections where relevant, local IPC/API exposure and permission checks.
- Define dashboard query/read models and refresh/streaming semantics for live telemetry, tasks, model usage and audit.
- Specify direct Agent chat, CEO delegation, approval inbox and action-result workflows.
- Define keyboard/accessibility requirements, error states, offline behavior and safe confirmation patterns.
- Add a platform packaging/update strategy and document why the selected GUI/API stack fits the constrained hardware.
- Keep voice optional and define explicit confirmation for ambiguous or sensitive commands.

### Phase 12 — Controlled cyber lab

**Existing coverage:** The plan now details the compromised-guest threat model, scenario manifest fields, isolation technology decision criteria, run lifecycle, host-enforced egress verification, snapshot/artifact integrity, emergency stop, resource caps and cleanup acceptance.

**Remaining work:**
- Define the lab threat model, trust boundaries and host compromise assumptions.
- Specify enforceable isolation controls for each candidate technology; documentation-only network diagrams are not sufficient.
- Define scenario lifecycle, image provenance, snapshot integrity, emergency stop and cleanup verification contracts.
- Define allowed simulator behavior and a safe scenario catalogue limited to lab-owned/authorized targets.
- Specify egress-denial tests, escape tests, resource exhaustion tests and recovery tests for each supported host OS.
- Define whether local laptop scenarios are reduced profiles and how remote lab execution is authenticated and bounded.
- Keep the virtualization/sandbox selection open until a comparative ADR is complete.

### Phase 13 — PFE demonstration and hardening

**Existing coverage:** The plan now details requirement-to-evidence lineage, benchmark protocol, residual-risk process, reliability fault injection, release/supply-chain evidence, PFE artifact package and demonstration gate.

**Remaining work:**
- Convert qualitative performance/resource goals into Owner-approved measurable thresholds tied to target hardware and representative workloads.
- Define a final requirements traceability matrix from PFE claims to implementation commits, tests, benchmarks and artifacts.
- Specify release build provenance, dependency/license inventory, SBOM/signing/checksum and rollback evidence as applicable.
- Define severity classification and acceptance/mitigation rules for residual security findings.
- Define benchmark datasets, repetitions, percentile reporting, variance and raw artifact retention.
- Ensure demo actions are constrained to safe lab operations and that any modifying action is optional, separately approved and independently verified.

## 4. Required shared artifacts before the blueprint gate closes

1. **Repository-aligned target tree:** existing path → target owner → planned change → phase → migration note.
2. **Contract register:** every shared schema/API/message with version, producer, consumer, owner, limits, failure semantics and fixtures. The [Phase 4–7 Canonical Contract Specifications](../architecture/CANONICAL_CONTRACT_SPECIFICATIONS_P4_P7.md) now provides the first consolidated field-level Markdown drafts; fixture IDs and exact limits remain open. Phase 5's [Security Lifecycle and Transition Specification](../security/PHASE_5_SECURITY_STATE_TRANSITIONS.md) adds authoritative transition tables and planned test IDs. Phase 4's [Evidence and Environment Lifecycle Specification](../evidence/PHASE_4_EVIDENCE_STATE_TRANSITIONS.md) defines ingestion through deletion lifecycles and planned tests.
3. **State-machine register:** [Cross-Phase State-Machine Register](../architecture/STATE_MACHINE_REGISTER.md) now provides the initial lifecycle inventory and transition constraints; each owning phase still needs detailed transition tables and test IDs.
4. **Data lifecycle matrix:** [Data Lifecycle and Classification](../architecture/DATA_LIFECYCLE_AND_CLASSIFICATION.md) and the [Phases 5–13 Owner Decision Baseline](PHASES_5_13_OWNER_DECISION_BASELINE.md) establish ratified handling defaults; numeric retention schedules, secret-store/key recovery implementation, backup objectives and physical Audit topology remain technical/policy inputs requiring evidence.
5. **Security traceability matrix:** [Security Traceability Matrix](../security/SECURITY_TRACEABILITY_MATRIX.md) now maps the initial threat set to controls and planned verification; detailed threat models and executed test evidence remain open.
6. **Acceptance traceability matrix:** [Acceptance Traceability Matrix](../testing/ACCEPTANCE_TRACEABILITY_MATRIX.md) defines phase-level requirements and expected artifacts; [Phases 8–13 Deterministic Test Specification](../testing/PHASES_8_13_DETERMINISTIC_TEST_SPECIFICATION.md) adds named scenario-level tests. Execution evidence, measured thresholds and artifact locations remain open.
7. **Dependency decision register:** candidate/selected status, version, license, OS support, maintenance, resource cost and ADR link.
8. **Phase handoff matrix:** prerequisite artifact, consumer phase, compatibility rule and gate condition.

## 5. Review protocol

For each finding:
1. Verify the relevant canonical architecture and accepted ADR.
2. Inspect the actual repository modules and schemas before proposing a target path.
3. Record conflicts as an Architectural Observation.
4. Update Markdown specifications only during the current preparation stage.
5. Keep uncertain technology choices open until supported by evidence and a decision record.
6. Recheck all links, phase names, ownership, dependencies and acceptance mappings after edits.
7. Update `PHASE_PLANNING_STATUS.md` only when the relevant coverage is actually complete.

## 6. Current gate decision

**Not ready to close.** Cross-phase contract, repository mapping, state-machine, data lifecycle, security traceability and acceptance traceability artifacts exist. The Owner-ratified P4 and P5–13 policy baselines are recorded; a consolidated field-level Markdown draft covers the first high-risk contracts in Phases 4–7 but is not an implementation schema. Fixture IDs, exact limits, Phase 8–13 canonical schemas, detailed state transitions, technology ADRs, measured/evaluator thresholds, exact test IDs and repository-wide consistency review remain. This is a documentation readiness judgment only; it does not change implementation status.

No Rust, Python, frontend, database, script or integration implementation is included or permitted by this audit.
