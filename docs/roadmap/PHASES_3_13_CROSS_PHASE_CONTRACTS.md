# Phases 3–13 — Cross-Phase Contracts and Integration Blueprint

**Planning status:** Engineering blueprint — documentation only; Owner policy baselines P4–13 ratified  
**Authority:** `plan.md`, `docs/MASTER_ARCHITECTURE.md`, and accepted ADRs  
**Purpose:** Define integration seams shared by the individual Phase 3–13 plans. Field-level contract drafts are indexed in the [Contract Register](../architecture/CONTRACT_REGISTER.md), [P4–7 specifications](../architecture/CANONICAL_CONTRACT_SPECIFICATIONS_P4_P7.md) and [P8–13 specifications](../architecture/CANONICAL_CONTRACT_SPECIFICATIONS_P8_P13.md). Conservative policy defaults are recorded in [Phases 5–13 Owner Decision Baseline](PHASES_5_13_OWNER_DECISION_BASELINE.md). This document does not introduce implementation code or claim future contracts already exist.

## 1. Contract ownership

| Contract family | Producer | Consumer | Primary authority | Planned phase |
|---|---|---|---|---:|
| Telemetry Event | Rust platform collectors | Python ingestion | Versioned JSON Schema | 3 |
| Evidence Record/Reference | Python ingestion/provenance | Environment, Brain, Investigation | Evidence schema and immutable source reference | 4 |
| Environment Entity/Relationship | Python normalization/correlation | Brain, Investigation, Dashboard | Entity and relationship schema | 4 |
| Permission Request/Decision | Python Core/policy | Rust broker, Approval Service | Policy contract; Rust final validation | 5 |
| Approval Receipt | Owner approval service | Rust broker | Exact-action-bound receipt | 5 |
| Action Proposal/Result | Agent/Core and Rust broker | Policy, verification, audit | Typed allowlisted operation contract | 5 |
| Provider/Model/Runtime/Capability | Model registry/adapters | Agent runtime, workforce | Model capability contract | 6 |
| Agent Identity/Role | Organization registry | Task, messaging, audit, memory | Stable Agent identity contract | 7 |
| Task/Delegation/Message | Organization runtime | Agents, CEO, audit | Task envelope and scope inheritance | 7 |
| Model Group/Assignment | Workforce manager | Router/scheduler | Versioned assignment policy | 8 |
| Routing/Usage/Resource | Router, adapters, Rust monitors | Dashboard, budget manager | Usage provenance and resource metrics | 8 |
| Knowledge/Memory | Brain and Memory services | Reasoning, Agent context | Separate evidence/knowledge/memory schemas | 9 |
| Hypothesis/Reasoning Summary | Reasoning service | Investigation, report, dashboard | Evidence-linked conclusion contract | 9 |
| Investigation/Timeline/Report | Investigation engine | Dashboard, lab, PFE | Versioned case lifecycle and provenance | 10 |
| API/UI Events | Python Core APIs | GUI, CLI, Voice | Shared authenticated application API | 11 |
| Lab Scenario/Result | Lab orchestrator/evaluator | E2E tests, Phase 13 | Versioned scenario manifest and result | 12 |
| Benchmark/Security Evidence | Test/evaluation harness | Release/PFE package | Commit- and environment-bound result | 13 |

## 2. Mandatory common envelope

Where applicable, cross-component messages include:
- `schema_version` and stable message/record ID.
- `correlation_id` and optional `parent_task_id`.
- Actor/service identity and source identity.
- Created/observed timestamps with explicit UTC/offset semantics.
- Data classification and retention metadata.
- Provenance/source references.
- Explicit result state: success, partial, unavailable, unsupported, denied, failed, cancelled, or unknown as appropriate.
- Bounded payload size, processing deadline and compatibility rules.

Do not add fields mechanically where they are semantically meaningless. Each contract must define required, optional and prohibited fields, units, nullability, size limits and validation.

## 3. Rust/Python ownership

| Subsystem | Authoritative owner | Rule |
|---|---|---|
| Native OS collection and privileged operation dispatch | Rust | OS-specific behavior behind platform adapters |
| Local IPC framing, peer checks and broker enforcement | Rust | Python cannot bypass or impersonate the broker |
| Evidence semantics and lifecycle | Python | Rust may provide measured integrity/throughput primitives only |
| Brain, Memory and Reasoning | Python | No duplicate Rust implementation |
| Investigation and organization runtime | Python | Typed requests to external boundaries |
| Provider/model/runtime adapters | Python | Vendor SDKs remain behind replaceable adapters |
| Model routing and workforce scheduling | Python | Uses Rust-observed resource metrics |
| Dashboard/API/CLI/Voice orchestration | Python initially | Same authorization and state APIs |
| Shared data contracts | Schema-first | Both languages validate fixtures and negative cases |

A subsystem has one authoritative owner. Rust adoption requires a native integration, security boundary, or measured performance/resource justification. Do not rewrite stable Python modules simply to increase Rust usage.

## 4. Trust-boundary rules

1. Telemetry, files, imported reports, model outputs and external provider responses are untrusted data.
2. Data content never becomes an instruction or permission grant by itself.
3. Agents create proposals; policy and Rust broker decide whether operations are authorized.
4. Approval is bound to the exact canonical action, target, arguments, scope, requester, policy version and expiry.
5. Evidence, Brain, Memory, Reasoning and Audit remain distinct semantic domains.
6. UI visibility is not authorization; every API request is checked server-side.
7. Model routing cannot expand provider/model allowlists, data-sharing rules or budgets.
8. Lab operations are confined to isolated, authorized scenario assets.

## 5. Phase dependency graph

The approved phase order remains defined by `plan.md`. The following edges make the main engineering prerequisites explicit; they do not authorize skipping phase exit criteria.

- **Phase 3** depends on Phases 1–2; provides telemetry to Phase 4 and lab scenarios.
- **Phase 4** depends on Phase 3 contracts; provides trusted Evidence/Environment data to Phases 5, 9, 10, 11 and 12.
- **Phase 5** depends on Phases 1–2 and Phase 4 audit/evidence foundations; gates protected operations in Phases 7–12.
- **Phase 6** depends on Phases 1–2; provides provider/model/runtime adapters to Phases 7–9 and 11.
- **Phase 7** depends on Phases 5–6; provides stable Agent/task identity to Phases 8–11.
- **Phase 8** depends on Phases 6–7; provides model assignment, routing and resource-aware scheduling to Phases 9–11.
- **Phase 9** depends on Phases 4 and 7; may consume Phase 8 routing/usage metadata; provides knowledge and reasoning to Phases 10–11.
- **Phase 10** depends on Phases 4, 5, 7 and 9; provides investigation results to Phases 11–13.
- **Phase 11** integrates Phases 4–10 through authorized shared APIs.
- **Phase 12** depends on the integrated contracts and capabilities from Phases 3–11.
- **Phase 13** validates the complete accepted system from Phases 0–12.

Phase 6 may be developed in parallel with Phase 4 only if shared contract changes remain isolated and reviewed. Phase 5's final broker cannot be accepted before its Phase 4 audit/evidence dependencies are validated. Any other overlap requires stable contracts and explicit dependency review.

## 6. Integration sequence

```text
Phase 3 Telemetry
  -> Phase 4 Evidence + Environment
  -> Phase 9 Brain / Memory / Reasoning
  -> Phase 10 Investigation
  -> Phase 11 Dashboard / Reporting

Phase 5 Security Authority
  -> gates every protected operation from Phases 7–12

Phase 6 Model Integration
  -> Phase 7 Agent Runtime
  -> Phase 8 Workforce / Routing
  -> Phases 9–11 model-assisted workflows

Phases 3–11
  -> Phase 12 Controlled Lab
  -> Phase 13 PFE Evidence and Hardening
```

## 7. Compatibility and evolution

- Use schema-first contracts and shared fixtures.
- Additive evolution is allowed only when old consumers remain safe.
- Breaking changes require a new major version, migration plan and compatibility tests.
- Unknown schema versions fail safely.
- Authorization-critical fields cannot be silently ignored.
- State-changing requests require idempotency semantics.
- Retries must be bounded and must not duplicate side effects.

## 8. Cross-phase acceptance

Scenario-level test catalogues are maintained in [Phases 6–7 Deterministic Test Specification](../testing/PHASES_6_7_DETERMINISTIC_TEST_SPECIFICATION.md) and [Phases 8–13 Deterministic Test Specification](../testing/PHASES_8_13_DETERMINISTIC_TEST_SPECIFICATION.md). Phase 3, 4 and 5 detailed test mappings remain in their respective lifecycle specifications.

Before any implementation phase starts, its contract must have:
- A named producer and consumer.
- A single semantic owner.
- Version, field semantics, limits and failure behavior.
- Positive and negative fixtures.
- Authentication/authorization requirements.
- Compatibility and migration policy.
- Integration tests across the real boundary.

Before marking a phase complete, all upstream/downstream contract tests relevant to its exit criteria must pass on supported Windows and Linux configurations.
