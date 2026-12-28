# Cross-Phase State-Machine Register — Phases 3–13

**Status:** Design baseline — documentation only; Owner policy baselines P4–P13 ratified; phase transition evidence remains open  
**Authority:** `plan.md`, Master Architecture, accepted ADRs and owning phase plans  
**Rule:** State labels below are proposed canonical lifecycle states, not claims that these state machines are implemented.

## 1. State-machine design rules

1. Every entity with a lifecycle has one authoritative state owner.
2. State changes are explicit commands/events; UI display state is never authoritative.
3. Every transition records actor/service identity, timestamp, correlation ID, prior state, next state, reason and relevant policy/version references.
4. Invalid transitions fail closed and do not partially mutate state.
5. Retries are idempotent using a stable operation/idempotency key.
6. Cancellation and timeout are explicit outcomes; they do not imply rollback of an already completed external effect.
7. Unknown/ambiguous outcomes remain distinguishable from success and failure.
8. Terminal records remain auditable; reopening creates a new lifecycle/revision rather than erasing history.
9. Owner approval is a separate event and never silently changes the Agent's authority.
10. Rust broker enforcement remains the final gate for sensitive operations; a lifecycle transition in Python cannot bypass it.
11. The conservative policy baselines for Phases 5–13 are authoritative in [Phases 5–13 Owner Decision Baseline](../roadmap/PHASES_5_13_OWNER_DECISION_BASELINE.md).

## 2. Lifecycle inventory

| Domain | Owner | Primary states | Terminal/exception states | Owning phase |
|---|---|---|---|---:|
| Telemetry collector | Rust telemetry supervisor | configured → starting → running → stopping | degraded, failed, stopped | 3 |
| Collection request | Core/telemetry scheduler | queued → admitted → collecting → emitted | denied, timed_out, cancelled, failed, partial | 3 |
| Evidence ingestion/raw record | Evidence Ingestion + Evidence Repository | received → bounded → validated → integrity_checked → persisted | rejected, quarantined, duplicate, conflict, failed | 4 |
| Evidence export | Export service | requested → scope_validated → verifying → redacted → packaged → exported | denied, failed, expired, aborted | 4 |
| Policy decision | Policy service; Rust broker rechecks | proposed → evaluated → allow/deny/approval_required | expired, indeterminate | 5 |
| Approval request/receipt | Owner approval service + Rust broker consumption | pending → approved/denied; issued → consumed | expired, revoked, cancelled, invalidated | 5 |
| Protected action | Rust broker | received → peer_authenticated → proposal_verified → policy_rechecked → approval_checked → audit_precommitted → executing → result_recorded → verifying | denied, expired, cancelled_before_execution, failed, partial, outcome_unknown, verification_failed, succeeded | 5 |
| Provider connection | Model adapter registry | configured → validating → ready | degraded, disabled, failed | 6 |
| Inference request | Agent/Core + adapter | queued → dispatched → streaming → completed | rejected, timed_out, cancelled, rate_limited, failed, outcome_unknown | 6 |
| Agent definition | Organization registry | draft → validated → active → suspended | retired, rejected | 7 |
| Agent task | Task runtime | created → queued → assigned → running → awaiting_input/approval → completed | cancelled, failed, timed_out, blocked | 7 |
| Delegation | Task runtime | proposed → policy_checked → accepted → dispatched | denied, expired, cancelled, failed | 7 |
| Model assignment | Workforce manager | draft → validated → active | suspended, expired, superseded, rejected | 8 |
| Scheduler reservation | Workforce scheduler | requested → admitted → reserved → released | rejected, expired, revoked, failed | 8 |
| Memory item | Memory service | candidate → validated → retained → expired | rejected, superseded, deletion_pending, deleted | 9 |
| Hypothesis | Reasoning/Investigation | proposed → evidence_linked → evaluated | supported, weakened, rejected, unresolved, superseded | 9/10 |
| Investigation case | Investigation service | created → triaged → investigating → review → closed | blocked, cancelled, reopened_as_revision | 10 |
| Intelligence enrichment | Adapter service | requested → fetched → normalized → attributed | unavailable, rejected, expired, failed | 10 |
| UI session | Core API | unauthenticated → authenticated → expired | revoked, logged_out, locked | 11 |
| Lab scenario run | Lab controller | defined → validated → provisioned → executing → collecting → evaluating → reset | rejected, aborted, failed, cleanup_required, completed | 12 |
| Benchmark run | Evaluation harness | planned → prepared → running → analyzed → accepted | failed, invalid, inconclusive | 13 |
| Release candidate | Release process | assembled → verified → approved → published | rejected, withdrawn, superseded | 13 |

## 3. Critical transition constraints

Phase 4's authoritative ingestion, derivation, entity/relationship, merge/split, correlation, export and retention/deletion transition tables plus planned tests P4-SM-001–020 are maintained in [Phase 4 Evidence and Environment Lifecycle Specification](../evidence/PHASE_4_EVIDENCE_STATE_TRANSITIONS.md).

Phase 5's authoritative transition tables, actor/precondition rules, atomic effects, audit events, retry/recovery semantics and named deterministic test catalogue are maintained in [Phase 5 Security Lifecycle and Transition Specification](../security/PHASE_5_SECURITY_STATE_TRANSITIONS.md). The summaries below remain the cross-phase index.

### 3.1 Telemetry and Evidence (Phases 3–4)

- Collector `running → degraded` must include a capability/error reason; it must not silently emit fabricated empty data.
- Collection `partial` is distinct from `succeeded`; truncation, permission denial and timeout metadata must survive ingestion.
- Evidence `received → validated` requires schema/version and bounded-payload checks.
- Evidence `validated → normalized` preserves raw-source linkage; normalization never overwrites raw evidence.
- Integrity failure routes to `quarantined` or `rejected`, never to trusted Brain/Investigation inputs.
- Supersession links old and new records; it does not rewrite historical evidence.

### 3.2 Policy, Approval and Action (Phase 5)

- `denied` is terminal for that proposal revision; changing parameters requires a new proposal.
- Approval is bound to the canonical action, target, parameters, scope, policy version and expiry.
- Any change to action parameters, target, actor, requested scope or relevant policy invalidates the receipt.
- A broker must independently authenticate the IPC peer and re-evaluate policy; caller-provided identity/approval strings are not proof.
- `cancelled_before_execution` is valid only when the broker can prove execution did not begin.
- If the broker loses certainty after dispatch, record `outcome_unknown`; never report success based only on a timeout.
- `verifying → succeeded` requires independent postcondition evidence. A command exit code alone is insufficient.
- Audit persistence failure behavior must be defined before enabling modifying operations. Default design: fail closed where the required audit record cannot be durably committed.

### 3.3 Models, Agents and Workforce (Phases 6–8)

- Provider/model capability declarations are not equivalent to tested capabilities.
- Inference `streaming → cancelled` stops further delivery and releases reservations; partial output remains marked partial.
- Agent identity is stable across model replacement; model changes create configuration revisions, not new Agent identities.
- CEO replacement does not change Owner authority, employee identity, permission grants or existing audit history.
- Task delegation cannot increase the parent Agent's scope or create new grants.
- Model assignment activation validates compatibility, data classification, policy allowlist and resource admission.
- Scheduler reservations have leases/expiry and must be released on completion, cancellation, timeout or worker loss.
- Fallback is a new routing decision with its own audit record; it cannot silently cross provider/data boundaries.

### 3.4 Memory, Investigation and Lab (Phases 9–12)

- Memory retention requires provenance, scope and policy validation; unsupported model output is not automatically retained as fact.
- Deletion/expiry must define treatment of derived indexes, caches, summaries and backups; evidence/audit retention exceptions must be explicit.
- Hypothesis states must preserve competing explanations and evidence that weakens a hypothesis.
- Investigation closure requires a reviewable summary, evidence snapshot and unresolved-items list.
- Reopening creates a new revision linked to the closed case.
- Lab execution requires validated manifest, isolation checks, resource caps and emergency-stop readiness before target startup.
- Cleanup failure is `cleanup_required`, not `completed`; the host must surface unresolved resources.

### 3.6 Phase 8–13 detailed lifecycle constraints

#### Phase 8 — Assignment and reservation

| Transition | Preconditions | Required effect |
|---|---|---|
| draft → validated | Schema, references, scope and policy checks pass | Pin assignment revision and validation result |
| validated → active | Owner-authorized activation; target capability and policy proof current | Publish immutable active revision |
| active → suspended/expired/superseded | Explicit policy event, expiry, or replacement revision | Stop new routing; preserve in-flight task lineage |
| requested → admitted → reserved | Hard constraints pass and capacity is atomically available | Create leased reservation before dispatch |
| reserved → released | Completion, cancellation, timeout or reconciled worker loss | Release exactly once and record reason |
| requested → rejected/expired/failed | Denial, deadline or admission failure | Typed reason; no dispatch or leaked capacity |

#### Phase 9 — Memory and hypothesis

| Transition | Preconditions | Required effect |
|---|---|---|
| candidate → validated | Provenance, classification, scope, schema and retention checks pass | Record validation evidence; do not yet imply long-term trust |
| validated → retained | Retention policy and access scope assigned; required Owner review completed | Persist policy version and scope |
| retained → expired | Versioned expiry condition reached | Block normal retrieval; begin dependency/hold evaluation |
| expired → deletion_pending → deleted | No blocking hold; all dependent copies enumerated and removed/verified | Preserve minimal permitted deletion audit; incomplete copies keep job pending |
| proposed → evidence_linked → evaluated | Supporting and contradicting references resolved; method/version pinned | Record alternatives, uncertainty and evaluation result |
| evaluated → supported/weakened/rejected/unresolved | Explicit evidence-based decision rule/reviewer disposition | Preserve prior state and decision history |

#### Phase 10 — Investigation and collection request

| Transition | Preconditions | Required effect |
|---|---|---|
| created → triaged → investigating | Authorized case scope and assigned owner/Agent | Pin case revision and initial evidence snapshot |
| investigating → review | Required evidence requests terminal or explicitly unresolved | Freeze review snapshot and list missing evidence |
| review → closed | Reviewer disposition, report revision and closure reason present | Close current revision without deleting history |
| closed → reopened_as_revision | New reason and authorization | Create linked case revision; preserve prior closed state |
| proposed → policy_checked → approved → collecting | Phase 5 authorization and applicable approval are valid | Dispatch only through approved collector capability |
| collection request → denied/expired/cancelled | Policy denial, deadline or cancellation | Preserve denial/unavailable reason and missing-evidence gap |

#### Phase 11 — Session and API command

| Transition | Preconditions | Required effect |
|---|---|---|
| unauthenticated → authenticated | OS/Owner authentication succeeds and session policy passes | Create server-side session with expiry and scope |
| authenticated → expired/revoked/logged_out/locked | Expiry, revocation, logout or security lock condition | Reject further protected requests and revoke session access |
| command received → authenticated → authorized | Valid session, server-derived principal and policy check | Bind request to principal, scope, API/schema revision and idempotency key |
| authorized → executing → completed | Command is permitted and downstream service returns known result | Persist command result and audit correlation |
| command → denied/cancelled/outcome_unknown | Denial, cancellation or uncertain downstream result | Typed result; never convert unknown to success |
| stream reconnect → reauthorized → resumed/snapshot_required | Session still valid and cursor accepted | Recheck scope; replay bounded events or fetch authorized snapshot |

#### Phase 12 — Lab scenario run

| Transition | Preconditions | Required effect |
|---|---|---|
| defined → validated → approved | Manifest schema, image digest, owner approval and scope pass | Pin immutable scenario revision |
| approved → provisioning → isolation_verified → ready | Host verifies isolation, default-deny egress, caps and emergency stop | No guest execution before all checks pass |
| ready → executing → collecting → evaluating | Runtime policy and resource monitors remain healthy | Record host-side observations and bounded artifacts |
| executing → stopping → cleanup → completed | Normal completion or controlled stop; all cleanup checks pass | Verify no orphaned guest resources or credentials |
| any active state → isolation_failed/aborted/failed | Isolation breach, cap breach, controller loss or emergency stop | Host-controlled containment; preserve bounded diagnostics |
| cleanup → cleanup_required | Any resource/copy cannot be verified removed | Block unsafe reuse until independent cleanup verification |

#### Phase 13 — Benchmark, claim and release

| Transition | Preconditions | Required effect |
|---|---|---|
| benchmark planned → prepared → running | Pinned build, hardware, dataset, method and approved threshold reference | Capture environment manifest and raw measurement stream |
| running → analyzed → accepted | Valid run, complete raw data, approved threshold and review | Store reproducible analysis and reviewer acceptance |
| running → invalid/inconclusive/failed | Environment drift, missing raw data, inadequate sample or execution failure | Preserve reason; do not publish acceptance claim |
| PFE claim proposed → evidence_linked → reviewed → accepted | Commit, tests, artifacts, checksums and limitation review present | Claim is accepted only for the evidence-supported scope |
| release assembled → verified → approved → published | Build/dependency/license/provenance checks and residual-risk gate pass | Publish exact artifact digest and platform support matrix |
| release → rejected/withdrawn/superseded | Gate failure, key compromise or replacement | Block distribution or revoke publication with audit record |

All transitions above require named tests and platform-specific evidence in the owning phase. They are design constraints, not implementation claims.

### 3.5 Dashboard and PFE (Phases 11–13)

- UI sessions are separate from Agent identity and cannot carry authority solely through browser/client state.
- Approval UI displays the exact operation/target/parameters that the broker will verify.
- A benchmark is `invalid` if the environment, dataset, build or measurement method deviates from the approved protocol.
- A release candidate is not `approved` until required tests, provenance and residual-risk review are attached.

## 4. Required transition record

Every persisted lifecycle transition should be traceable to a common event envelope with:
- Entity type and stable entity ID.
- Lifecycle revision and transition ID.
- Prior state and next state.
- Actor/service identity reference.
- UTC timestamp plus monotonic ordering/correlation where needed.
- Reason code and bounded diagnostic detail.
- Correlation/causation IDs.
- Relevant schema, policy, Agent configuration, routing or scenario version.
- Evidence and audit references.
- Idempotency key for retried commands.

The exact shared envelope should reuse the existing Audit Event v1 where its semantics fit; do not create a competing generic audit schema. Domain-specific transition payloads remain separately versioned.

## 5. Required tests

- Every allowed transition succeeds and every prohibited transition is rejected.
- Concurrent transitions cannot produce impossible states or lose audit history.
- Duplicate commands are idempotent.
- Cancellation and timeout are tested before, during and after side effects.
- Process crash/restart recovery preserves state and identifies uncertain outcomes.
- Expired approvals, assignments, reservations and sessions cannot be reused.
- Corrupt, missing or delayed events do not advance authoritative state.
- State-machine model/property tests cover legal transition graphs.
- Windows/Linux tests cover platform-specific broker, collector, process and IPC behavior.
- Replayed event histories reconstruct the same final state and expose gaps/tampering.

## 6. Phase-level completion requirement

Each owning phase must refine its row into a complete transition table containing:
- Command/event name and initiator.
- Preconditions and authorization.
- State mutation and transactional boundary.
- Emitted audit/domain events.
- Retry/idempotency behavior.
- Timeout/cancellation/compensation semantics.
- Recovery after process or host failure.
- Unit, contract, integration and adversarial test IDs.

Deterministic test catalogues for the later phases are maintained in [Phases 6–7 Deterministic Test Specification](../testing/PHASES_6_7_DETERMINISTIC_TEST_SPECIFICATION.md) and [Phases 8–13 Deterministic Test Specification](../testing/PHASES_8_13_DETERMINISTIC_TEST_SPECIFICATION.md). Phase 3, 4 and 5 detailed test mappings remain in their respective lifecycle specifications. This register is a cross-phase index, not a substitute for those detailed phase specifications.
