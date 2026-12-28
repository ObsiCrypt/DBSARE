# Phase 5 — Security Lifecycle and Transition Specification

**Status:** Detailed design draft — documentation only  
**Authority:** Phase 5 plan, Security Architecture, Canonical Contract Specifications P4–P7, Cross-Phase State-Machine Register  
**Purpose:** Define the security-critical transitions that must be implemented and verified before any modifying operation can be enabled.

## 1. Non-negotiable invariants

1. Owner is the only authority that can create or revoke Owner-level grants and issue approvals.
2. CEO, employee Agents, models, UI clients and Python orchestration cannot grant permissions or approve their own proposals.
3. Rust Enforcement Broker is the final enforcement point for every protected operation.
4. Broker authenticates its IPC peer and independently revalidates identity, proposal digest, policy revision, grant, target, approval, expiry and operation parameters.
5. Missing, stale, contradictory or unverifiable security state produces denial or `indeterminate`; never implicit allow.
6. Required audit durability is a precondition for dispatch. If required audit cannot be committed, the broker does not execute.
7. A timeout after dispatch is not proof of failure or rollback. Uncertain outcomes remain `outcome_unknown`.
8. Success requires independent postcondition evidence, not only an exit code or provider response.
9. The initial implementation scope is observe-only. Modifying operations remain disabled until a separate Owner-approved operation catalogue and release gate exist.

## 2. Authoritative state owners

| Entity | Authoritative owner | Non-authoritative participants |
|---|---|---|
| Actor authentication session | OS authentication boundary / trusted identity service | UI, Agent, model |
| Permission Grant | Policy/Permission service with Owner authority | CEO, employee Agent, model |
| Action Proposal | Core workflow; immutable once submitted for evaluation | Requesting Owner/Agent |
| Policy Decision | Policy service; rechecked by Rust broker | UI, Agent |
| Approval Request/Receipt | Owner Approval service; broker validates receipt | Requesting Agent, CEO |
| Execution lifecycle | Rust Enforcement Broker | Python orchestrator, UI |
| Verification Result | Independent observation/verification service | Broker result reporter |
| Audit event | Authenticated event writer + durable audit persistence | Any component submitting unauthenticated claims |

## 3. Permission Grant lifecycle

### 3.1 States

`draft` → `validated` → `active` → (`revoked` | `expired`)

Alternative terminal state: `rejected`.

### 3.2 Transition table

| Transition | Initiator | Preconditions | Atomic effects | Audit event | Failure/recovery |
|---|---|---|---|---|---|
| draft → validated | Policy service | Authenticated Owner request; subject exists; capabilities and resource scope are typed and bounded | Validate grant shape and policy compatibility; no authority becomes active | `grant.validated` | Invalid fields reject; no partial grant is stored. |
| validated → active | Owner approval workflow | Owner authenticated; expiry, scope and policy revision valid | Persist immutable grant revision and active status | `grant.activated` | Audit commit failure prevents activation. Retry is idempotent by request ID. |
| active → revoked | Owner or authorized security administrator under Owner policy | Grant currently active; authenticated revoker | Mark revoked with effective timestamp; increment revision; invalidate caches/leases | `grant.revoked` | Broker must fail closed if revocation freshness cannot be established. |
| active → expired | Policy service / broker evaluation | Trusted time reaches expiry | Treat grant as unusable; persist expiry transition asynchronously without extending validity | `grant.expired` | Clock uncertainty must not extend grant lifetime. |
| draft/validated → rejected | Policy service or Owner | Validation/approval denied | Record terminal reason; no authority issued | `grant.rejected` | New request requires new grant identity or explicit new revision policy. |

**Grant invariants**
- Grant scope is a typed intersection of subject, capability, target and constraints; wildcards are not permitted in the initial catalogue.
- Expiry is mandatory.
- Revocation takes effect at the broker before any subsequent dispatch. Cached grants are bounded by an explicit freshness policy.
- Agent/CEO requested capabilities are not grants.
- Grant mutation is revisioned; previous audit history is immutable.

## 4. Action Proposal lifecycle

### 4.1 States

`created` → `validated` → `evaluated` → one of:
- `denied` (terminal for this proposal revision)
- `awaiting_owner_approval`
- `authorized_for_broker`

Subsequent broker lifecycle is defined in Section 6.

### 4.2 Transition table

| Transition | Initiator | Preconditions | Atomic effects | Audit event | Failure/recovery |
|---|---|---|---|---|---|
| create → created | Owner/Agent/Core | Authenticated requester; bounded request envelope | Assign proposal ID/revision and idempotency key; freeze requested parameters | `action.proposed` | Duplicate idempotency key returns existing proposal; conflicting payload is rejected and audited. |
| created → validated | Core contract validator | Operation ID exists in allowlist; typed parameters, target, scope and deadline valid | Store canonical proposal representation and digest | `action.validated` | Invalid/unknown operation is rejected; no policy evaluation or dispatch. |
| validated → evaluated | Policy service | Actor authentication and current policy/grant state available | Evaluate deny-first policy order; bind decision to proposal digest and policy revision | `policy.evaluated` | Missing identity/policy/grant source yields indeterminate/deny. |
| evaluated → denied | Policy service | Explicit deny or indeterminate result | Mark proposal revision terminal; record reason codes | `action.denied` | Parameter changes require a new proposal revision. |
| evaluated → awaiting_owner_approval | Policy service | Decision requires approval; exact digest available | Create approval request bound to immutable proposal | `approval.requested` | If audit/approval persistence fails, remain non-dispatchable. |
| evaluated → authorized_for_broker | Policy service | Allow decision; approval not required; grants and deadline valid | Create broker handoff reference; no operation executed yet | `action.authorized` | Authorization expires; broker must re-evaluate all conditions. |
| awaiting_owner_approval → authorized_for_broker | Approval service | Valid authenticated Owner approval; receipt bound to exact proposal and policy revision | Persist receipt and handoff reference | `approval.accepted` | Denial/expiry/revocation does not dispatch; changed action requires new approval. |

**Proposal invariants**
- Any change to requester, operation, target, parameters, scope, classification, deadline or policy binding invalidates the prior digest/approval.
- An allow decision is not execution. Only the broker can dispatch.
- A model tool call is a proposal and never a direct operation.

## 5. Approval Request and Receipt lifecycle

### 5.1 States

`pending` → `approved` or `denied`; pending may also become `expired`, `revoked` or `cancelled`.

A receipt transitions from `issued` → `consumed`; it may instead become `expired`, `revoked` or `invalidated`.

### 5.2 Transition table

| Transition | Initiator | Preconditions | Atomic effects | Audit event | Failure/recovery |
|---|---|---|---|---|---|
| create → pending | Approval service | Proposal requires approval; proposal digest and policy revision are fixed | Persist exact approval request and expiry | `approval.requested` | No request shown to Owner until durable record exists. |
| pending → approved | Owner via authenticated UI/API | Owner re-authenticated as required; displayed action equals canonical proposal; request not expired | Persist Owner decision; create integrity-protected receipt with unique nonce | `approval.approved` | UI/client state alone cannot authorize. Retry returns same decision/receipt. |
| pending → denied | Owner | Authenticated Owner decision | Persist denial; proposal remains non-dispatchable | `approval.denied` | Denial is terminal for this request. |
| pending → expired | Approval service/broker | Trusted time passes expiry | Mark request unusable | `approval.expired` | Clock uncertainty fails closed. |
| pending/approved → revoked | Owner or trusted policy authority | Authenticated revocation; receipt not irreversibly consumed for dispatch | Invalidate receipt and broker cache | `approval.revoked` | Broker must check revocation freshness before dispatch. |
| issued → consumed | Rust broker | All receipt bindings match; nonce unused; broker transaction can atomically consume | Consume nonce and persist dispatch authorization boundary | `approval.consumed` | Concurrent replay attempts: at most one succeeds. |
| issued → invalidated | Rust broker/Policy service | Digest, target, actor, scope or policy revision mismatch | Mark receipt unusable | `approval.invalidated` | New proposal and approval required. |

**Approval invariants**
- Receipt binds requester, approver, operation, exact target, canonical parameters, scope, proposal revision, policy revision, nonce and expiry.
- Receipt cryptography and key custody are unresolved ADR items; no algorithm is selected by this document.
- Receipt consumption and dispatch authorization must be race-safe and idempotent.
- A receipt is not transferable to another actor, target, proposal or broker context.

## 6. Rust Broker execution lifecycle

### 6.1 States

`received` → `peer_authenticated` → `proposal_verified` → `policy_rechecked` → `approval_checked` (when required) → `audit_precommitted` → `executing` → `result_recorded` → `verifying` → `succeeded`.

Terminal/exception states: `denied`, `expired`, `cancelled_before_execution`, `failed`, `partial`, `outcome_unknown`, `verification_failed`.

### 6.2 Transition table

| Transition | Initiator | Preconditions | Atomic effects | Audit event | Failure/recovery |
|---|---|---|---|---|---|
| receive → received | Rust broker | Bounded IPC frame; supported protocol version | Allocate request correlation and bounded operation context | `broker.request_received` | Oversized/malformed frame rejected before allocation growth. |
| received → peer_authenticated | Rust broker | OS-authenticated IPC peer and permitted service/process identity | Bind authenticated peer to actor/service identity | `broker.peer_authenticated` | Caller-provided actor ID is ignored as proof; authentication failure denies. |
| peer_authenticated → proposal_verified | Rust broker | Canonical digest, schema, operation ID, target and parameters valid | Recompute proposal digest; resolve exact operation adapter | `broker.proposal_verified` | Unknown operation/parameter or digest mismatch denies. |
| proposal_verified → policy_rechecked | Rust broker + policy service | Current policy/grant revision can be fetched and validated | Re-evaluate actor, capability, scope, target, expiry and classification | `broker.policy_rechecked` | Policy unavailable/stale/indeterminate denies. |
| policy_rechecked → approval_checked | Rust broker | Approval required and receipt supplied | Verify cryptographic proof, exact digest, approver, expiry, nonce and revocation state | `broker.approval_checked` | Any mismatch/unknown state denies; replay denied. |
| policy_rechecked/approval_checked → audit_precommitted | Rust broker + audit persistence | All authorization checks pass; required audit store durable | Commit pre-dispatch intent and authorization references | `broker.dispatch_intent` | Audit unavailable or commit uncertain: do not dispatch; reconcile by idempotency key. |
| audit_precommitted → executing | Rust broker | Operation adapter remains allowlisted; target re-resolved and matches; limits valid | Dispatch one bounded operation; mark side-effect boundary | `broker.execution_started` | Crash after dispatch boundary may be outcome_unknown. |
| executing → result_recorded | Rust broker | Operation returns or timeout/crash recovery establishes bounded result | Record exit/result metadata and bounded output reference | `broker.execution_result` | No raw secret output; timeout does not imply rollback. |
| result_recorded → verifying | Verification workflow | Independent observation source available | Request postcondition observation bound to target and operation | `broker.verification_started` | Missing observer yields inconclusive, not success. |
| verifying → succeeded | Verification service | Required postcondition evidence proves expected state | Persist verification evidence and final success | `broker.execution_verified` | Contradictory or insufficient evidence blocks success. |
| any pre-dispatch state → denied/expired | Rust broker | Failed validation, policy, approval, target or expiry check | No side effect; persist reason | `broker.execution_denied` | Denial is terminal for that proposal dispatch attempt. |
| executing → partial/outcome_unknown | Rust broker/recovery service | Timeout, crash, disconnect or incomplete result after dispatch | Record uncertainty and reconcile via observation; never retry blindly | `broker.outcome_uncertain` | Owner review or safe idempotent reconciliation required. |
| pre-dispatch → cancelled_before_execution | Rust broker | Cancellation received and broker can prove dispatch has not begun | Persist cancellation and release reservations | `broker.cancelled` | After dispatch, cancellation cannot be represented as proof of rollback. |

### 6.3 Broker safety rules

- The operation registry contains typed, bounded operations only. Generic shell, arbitrary script execution and unbounded command passthrough are prohibited.
- The broker validates parameter length/count/range, target scope, timeout, output cap and resource cap before dispatch.
- The target is resolved again immediately before dispatch to reduce time-of-check/time-of-use errors.
- Broker restart must reconcile in-flight operation IDs against durable intent/result records and independent postcondition observations.
- A broker crash after durable dispatch intent but before a known result is `outcome_unknown` unless evidence proves dispatch did not occur.
- Automatic retry is allowed only for explicitly idempotent operations with verified idempotency semantics.
- Audit persistence failure before dispatch blocks execution. Post-dispatch audit failure raises a critical integrity condition and requires recovery; it must not be hidden.
- No UI, Agent, Python service or provider adapter can invoke a privileged platform operation outside the broker.

## 7. Verification lifecycle

### 7.1 States

`requested` → `observing` → `verified` | `not_verified` | `contradicted` | `inconclusive`.

### 7.2 Transition requirements

| Transition | Preconditions | Required evidence | Outcome |
|---|---|---|---|
| requested → observing | Execution result exists and target identity is still resolvable | Independent observer and observation policy | Begin bounded postcondition check. |
| observing → verified | All required postconditions observed on intended target | Evidence refs, observer identity/version, observation time | Broker may report succeeded. |
| observing → not_verified | Expected postcondition absent within defined observation window | Observation result and reason | Operation is not claimed successful. |
| observing → contradicted | Evidence proves a conflicting state | Contradicting evidence refs | Escalate and retain evidence. |
| observing → inconclusive | Observer unavailable, stale, partial or contradictory without resolution | Explicit limitation and evidence refs | Outcome remains unknown; no success claim. |

Verification must define per-operation postconditions before the operation is eligible for the allowlist. A generic “command returned zero” predicate is insufficient.

## 8. Audit transaction boundaries

| Boundary | Required durable record before proceeding | Failure behavior |
|---|---|---|
| Grant activation/revocation | Owner identity, grant revision, scope and decision | Grant not activated/revoked until durable state is confirmed; stale broker cache fails closed. |
| Policy decision | Proposal digest, actor, policy revision, result and reasons | Proposal remains non-dispatchable. |
| Approval issuance | Exact action digest, approver, nonce, expiry and integrity proof | No receipt exposed or accepted. |
| Broker dispatch | Authenticated peer, exact target/action, policy and approval refs, idempotency key | Do not dispatch if precommit cannot be confirmed. |
| Execution result/verification | Broker instance, operation result, observation evidence and final state | Preserve outcome_unknown and raise integrity alert if audit unavailable. |

The audit store owner, append-only mechanism, integrity anchoring, retention and restore objectives remain cross-phase ADR/Owner decisions. These decisions are release blockers for modifying operations.

## 9. Deterministic test catalogue

These are planned test identifiers, not claims of execution.

| Test ID | Scenario | Expected result |
|---|---|---|
| P5-SM-001 | Agent attempts to create or modify a grant | Denied; no grant state change. |
| P5-SM-002 | Grant activation without authenticated Owner approval | Rejected; no active grant. |
| P5-SM-003 | Expired/revoked grant presented to broker | Denied before dispatch. |
| P5-SM-004 | Forged actor ID or permission list in IPC payload | Identity derived from OS peer; forged fields have no authority. |
| P5-SM-005 | Unknown operation or extra parameter | Denied before dispatch. |
| P5-SM-006 | Proposal parameter/target/scope changed after approval | Digest mismatch; receipt invalidated. |
| P5-SM-007 | Approval nonce replay under concurrent requests | At most one consume/dispatch; all replays denied. |
| P5-SM-008 | Approval expires between UI approval and broker dispatch | Denied by broker. |
| P5-SM-009 | Policy service unavailable or revision stale | Fail closed; no dispatch. |
| P5-SM-010 | Audit store unavailable before dispatch precommit | No operation dispatched. |
| P5-SM-011 | Broker crashes before dispatch boundary | Recover as not executed only if durable evidence proves it. |
| P5-SM-012 | Broker crashes after dispatch boundary | outcome_unknown until independently reconciled. |
| P5-SM-013 | Operation returns success code but postcondition absent | Not verified; never succeeded. |
| P5-SM-014 | Cancellation before dispatch | cancelled_before_execution. |
| P5-SM-015 | Cancellation after dispatch with uncertain side effect | partial/outcome_unknown; no rollback claim. |
| P5-SM-016 | Direct Python/UI/Agent attempt to invoke protected OS path | Denied by OS/broker boundary. |
| P5-SM-017 | Output exceeds operation cap or contains secret canary | Truncated/rejected and redacted; no secret leakage. |
| P5-SM-018 | Windows unauthorized named-pipe peer / Linux unauthorized UDS peer | Connection or request denied. |
| P5-SM-019 | Revocation races with dispatch | Broker's authoritative check determines order; revoked grant cannot authorize later dispatch. |
| P5-SM-020 | Duplicate request with same idempotency key and same payload | Existing outcome returned/reconciled; no duplicate side effect. |

### Evidence artifacts required

- State-transition conformance report.
- Broker peer-authentication and cross-account/platform denial report.
- Approval binding/replay/expiry report.
- Audit precommit, crash-recovery and tamper-evidence report.
- Operation allowlist and parameter-boundary report.
- Independent postcondition verification report.
- Bypass-attempt denial report.

No test result or artifact is claimed by this plan.

## 10. Implementation-level decisions and blockers

The Owner-ratified Phase 5 policy baseline is recorded in [Phases 5–13 Owner Decision Baseline](../roadmap/PHASES_5_13_OWNER_DECISION_BASELINE.md), under P5-BL-01–04. The P5-OD items below are distinct, operation/platform-specific implementation decisions; policy ratification does not select cryptographic algorithms, platform identity adapters, operation-by-operation verification sources or numeric revocation freshness bounds.

| Decision ID | Remaining implementation decision | Required before |
|---|---|---|
| P5-OD-01 | Approval signature/MAC algorithm, canonicalization and key custody/rotation/recovery | Approval implementation |
| P5-OD-02 | Audit store owner, append-only/tamper-evidence mechanism, durability and retention | Any modifying operation |
| P5-OD-03 | Initial observe-only operation catalogue and per-operation parameter/output/time limits | Broker operation registry |
| P5-OD-04 | Windows service/process identity and named-pipe peer authentication model | Windows broker implementation |
| P5-OD-05 | Linux service/process identity and UDS peer authentication model | Linux broker implementation |
| P5-OD-06 | Independent observer/postcondition source for each allowlisted operation | Operation eligibility |
| P5-OD-07 | Revocation propagation/freshness bound and behavior during policy-service outage | Broker release gate |

Until these implementation decisions are resolved through the relevant security ADRs, operation contracts and tests, the broker may be designed and tested in non-production/read-only mode only. Modifying operations remain disabled. The ratified baseline does not waive any of these prerequisites.

## 11. Handoff

Phase 5 provides authenticated actor references, grants, policy decisions, approvals, broker execution records and verification evidence to Phases 7–13. Phase 5 consumes Evidence and Audit contracts from Phases 1 and 4 and model/Agent proposals from Phases 6 and 7. No downstream phase may weaken these enforcement invariants.
