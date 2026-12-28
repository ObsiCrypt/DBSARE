# Phase 5 — Security Authority and Execution

**Planning status:** Engineering blueprint — documentation only  
**Authority:** `plan.md`; canonical security design: `docs/security/SECURITY_ARCHITECTURE.md`  
**Implementation status:** Existing Python policy is only a partial foundation. The Rust enforcement broker and approval system are not implemented.

## 1. Objective

Create an independent, deny-by-default security authority that validates every sensitive operation and provides a non-bypassable final enforcement boundary outside all LLMs, Agents, and user interfaces.

## 2. Scope

- Actor and service identity, authentication of local IPC peers, scoped capability grants, expiry and revocation.
- Versioned Action Proposal and Policy Decision contracts.
- Policy evaluation, approval workflow, approval receipts bound to exact operation/target/parameters.
- Rust-owned enforcement broker and bounded operation registry.
- Parameter validation, resource limits, cancellation, timeout, audit, and independent outcome verification.
- Read-only operations first; modifying operations remain disabled until separately justified and approved.

Out of scope: unrestricted shell, arbitrary code execution, self-authorized Agent permissions, generic remote command execution, and production deployment.

## 3. Trust and authority model

Owner is the ultimate administrative authority. CEO and Employee Agents can request or propose actions but cannot create grants or approve their own requests. Python Core orchestrates requests and evaluates workflow context. Rust broker independently validates identity, policy version, grant scope, target, operation, expiry, approval receipt, parameter constraints, and resource limits before execution.

The broker must fail closed if policy, identity, IPC peer, approval, or target cannot be verified. UI visibility and model confidence have no authorization meaning.

## 4. Action lifecycle

```text
Agent / User Request
 -> Structured Action Proposal
 -> Schema and Parameter Validation
 -> Actor Authentication
 -> Policy Evaluation
 -> Scope / Target / Expiry Checks
 -> Owner Approval when required
 -> Signed or integrity-protected Approval Receipt
 -> Rust Broker Revalidation
 -> Allowlisted Bounded Operation
 -> Result Validation
 -> Independent Verification
 -> Append-only Audit
```

Approval is bound to a canonical digest of the exact action, target, arguments, scope, policy version, requester, expiry, and nonce. Any change invalidates the approval.

## 5. Component responsibilities

| Component | Responsibility | Owner |
|---|---|---|
| Identity Registry | Stable actor/service identities and trust status | Python control plane + OS peer identity |
| Permission Registry | Grants, scopes, expiry, revocation | Python policy service; Rust verifies |
| Policy Engine | Deterministic allow/deny/approval decision | Python policy logic; Rust final validation |
| Approval Service | Owner interaction and immutable approval receipt | Python |
| Action Contract | Typed proposal/result/decision schemas | Shared |
| Enforcement Broker | Final independent checks and dispatch | Rust |
| Operation Adapters | Small explicit platform-specific operations | Rust |
| Audit Service | Correlated decisions, approvals, execution and verification | Shared contract; durable store |
| Verification Service | Verify observed postcondition, not just process exit | Python workflow + trusted observation |

## 6. Proposed project structure

```text
dbsare/
  security/
    identity/
    policy/
    permissions/
    approvals/
    action_contracts/
    audit/
    verification/
rust/
  crates/
    enforcement-broker/
    operation-registry/
    platform-operations/
schemas/
  v1/actions/
  v1/approvals/
  v1/policy/
tests/
  security/
  integration/enforcement/
  adversarial/
```

Reconcile with the existing Rust workspace and Python package before implementation.

## 7. Operation model and constraints

Expose named operations with typed arguments, explicit target classes, read/modify classification, maximum duration, resource budgets, cancellation semantics, and expected postconditions. Do not expose a generic shell or command string. Initial allowlist should be observe-only and narrowly scoped; any modifying operation requires a separate threat-model review and Owner-approved ADR.

## 8. Technology and dependency policy

Use existing Phase 2 IPC and OS peer controls as the transport foundation. Prefer OS-native identity/ACL mechanisms and Rust standard library where practical. Cryptographic receipt format, key custody, Windows service identity, Linux service account, and sandbox mechanism require explicit threat-model review and ADR before implementation. Do not invent cryptographic guarantees from plain JSON or caller-supplied IDs.

## 9. Security test plan

- Forged actor, spoofed IPC peer, cross-account access, replay, expired/revoked grant.
- Modified approval arguments, wrong target, stale policy version, duplicate nonce.
- Parameter injection, path traversal, symlink/reparse-point races, oversized payloads.
- Agent/CEO attempts to self-grant, delegate broader scope, or bypass Core.
- Broker unavailable, policy unavailable, audit unavailable, verifier unavailable: all fail closed for protected actions.
- Timeout, cancellation, partial failure, crash/restart, and postcondition mismatch.
- Fuzz contract parsers and operation argument validators.
- Verify audit completeness without leaking secrets.

## 10. Exit criteria

- [ ] Identity and capability models are versioned and tested.
- [ ] Policy is deny-by-default and deterministic.
- [ ] Approval receipts are bound to exact action, target, scope, and expiry.
- [ ] Rust broker independently validates every protected operation.
- [ ] No generic shell or arbitrary execution surface exists.
- [ ] Least privilege, revocation, replay resistance, and peer authentication pass adversarial tests.
- [ ] Fail-closed behavior is verified for all critical dependency failures.
- [ ] Every decision and execution has correlated audit evidence.
- [ ] Postconditions are independently verified.
- [ ] Windows/Linux security test suites pass.

## 11. Detailed lifecycle specification\n\nThe phase-owned transition tables, authoritative state owners, audit transaction boundaries, broker crash semantics, verification lifecycle, deterministic test IDs and Owner blockers are specified in [Phase 5 Security Lifecycle and Transition Specification](../security/PHASE_5_SECURITY_STATE_TRANSITIONS.md). That document refines this plan; it does not claim implementation or authorize modifying operations.\n\n## 12. Dependencies and handoff

Depends on Phases 1–2 contracts/IPC and Phase 4 evidence/audit foundations. Establishes the authority boundary required by Phases 7–12. No later Agent, model, dashboard, or lab component may bypass this broker.

## Detailed engineering specification

### 1. Actor and service identity model

Separate these identities:
- **Human Owner identity:** authenticated local user/session with administrative authority.
- **Agent identity:** stable DBSARE identity (CEO or employee) independent of model.
- **Service identity:** Core, policy service, approval service, Rust broker, collector, storage or adapter process.
- **Model/provider identity:** execution endpoint metadata; never an actor with authorization authority.
- **OS process identity:** platform-authenticated process/service/user principal used to bind local IPC peers.

An actor reference in a request is only a claim until bound to an authenticated session or OS-authenticated service identity. The broker must derive the calling service principal from the OS IPC channel and verify that the principal is permitted to represent the claimed Agent/service. Model output cannot authenticate a human or service.

Identity lifecycle must define creation, activation, suspension, revocation, key/session rotation, process restart and recovery. Reusing an Agent ID or service identity for a different principal is prohibited.

### 2. Permission and capability grant model

A grant contains:
- Stable grant ID and revision.
- Subject identity and subject type.
- Allowed operation IDs and typed parameter constraints.
- Target class and optional exact target scope.
- Resource/time/output limits.
- Data classification and context constraints.
- Issuer/approver identity and policy basis.
- Issued-at, not-before, expiry and revocation state.
- Delegation rule (default: non-delegable).
- Audit references.

Grant invariants:
- Owner alone can create or expand administrative grants.
- CEO/employee Agents cannot approve their own grants or create grants for other Agents.
- Delegation can only narrow scope and expiry; it cannot broaden operation, target or resource limits.
- Expired/revoked grants are rejected at broker execution time, not only when the proposal is created.
- Model/provider capability declarations never become permission grants.
- A dashboard toggle is a request to change policy, not proof that the policy changed.

### 3. Policy evaluation order

For every action proposal:
1. Validate schema version, payload bounds and typed parameters.
2. Authenticate caller/service peer and bind actor identity.
3. Resolve current grant and revocation state.
4. Validate operation ID against the explicit operation registry.
5. Resolve target identity and ensure target binding cannot be changed after approval.
6. Check data classification, scope, platform and environment constraints.
7. Check operation-specific limits, deadline, rate and resource ceilings.
8. Determine whether Owner approval is required by operation/risk policy.
9. Produce a versioned allow/deny/approval-required decision with reason codes.
10. Revalidate all security-sensitive conditions in the Rust broker immediately before dispatch.

Any missing/ambiguous identity, grant, target, policy, approval or required audit capability returns deny/indeterminate. No implicit allow based on Agent role, CEO status or model confidence.

### 4. Approval receipt and cryptographic design

The receipt must bind:
- Receipt ID and schema version.
- Authenticated approver identity/session reference.
- Requester and service/Agent identity.
- Action proposal digest and canonicalization version.
- Operation ID, exact target, exact typed parameters and scope.
- Grant ID/revision and policy version.
- Issued-at, expiry, nonce and single-use/replay state.
- Approval decision and audit correlation.

Cryptographic choice is an ADR decision, not hardcoded here:
- Evaluate authenticated server-side approval records with broker-authenticated retrieval versus signed/MAC-protected portable receipts.
- If signatures/MACs are selected, specify algorithm, key custody, rotation, revocation, verification library, platform support and compromise recovery.
- Never store signing keys in the repository, ordinary config, logs or Agent memory.
- A plain JSON object, UUID or caller-supplied approval ID is not cryptographic proof.
- Canonicalization must be identical at approval creation and broker verification.
- Any changed field invalidates the approval; receipts are single-use unless a narrowly justified idempotent operation contract explicitly defines otherwise.

### 5. Rust broker and operation registry

The broker is the final enforcement point. It:
- Authenticates the OS IPC peer.
- Parses bounded, versioned contracts.
- Resolves policy/grant/approval from trusted sources.
- Validates operation and target again at execution time.
- Enforces per-operation timeout, output, resource and concurrency bounds.
- Dispatches only explicit platform adapters.
- Emits execution and verification correlation data.
- Records partial/unknown outcome when it cannot prove success or non-execution.

Initial operation registry:
- Read-only host/service/process/network metadata queries already covered by the approved telemetry scope.
- Explicit health/status operations for DBSARE-owned services.
- No arbitrary shell, script, command string, remote execution, persistence modification, account modification, firewall modification, service start/stop, file deletion or credential access in the initial allowlist.
- Any later modifying operation requires its own threat model, parameter schema, rollback/compensation plan, independent verifier and Owner-approved ADR.

### 6. Independent verification

Verification must use an observation path independent of the action's claimed return value where feasible:
- Define expected postcondition per operation.
- Define authoritative observation source and freshness.
- Distinguish succeeded, failed, partial and outcome_unknown.
- Preserve pre-state and post-state evidence references for modifying operations.
- A process exit code, HTTP status or Agent statement alone is not proof of the desired system state.
- If verification source is unavailable or contradictory, report unknown/inconclusive and do not retry a potentially non-idempotent action automatically.

### 7. Audit transaction and failure semantics

Before enabling any modifying operation, define:
- Which component writes proposal, decision, approval, dispatch, result and verification events.
- Whether each required event is durably committed before or after the corresponding state transition.
- How the broker authenticates audit writer identity.
- How audit storage outage, disk-full, corruption and restore mismatch affect action availability.
- How append-only/tamper-evidence is implemented and independently checked.
- How retention and deletion exceptions interact with evidence and PFE needs.

Safe initial rule: if a protected operation requires an audit event and the required durable audit capability is unavailable, do not dispatch. Read-only health/diagnostic behavior may use a separately defined degraded mode that does not claim an audited protected action occurred.

### 8. Broker crash and recovery semantics

- Before dispatch: a crash leaves the action unexecuted only if the broker can prove dispatch did not begin.
- During/after dispatch: if outcome cannot be established, persist outcome_unknown and require observation before retry.
- Never blindly replay a non-idempotent operation after broker restart.
- Idempotency keys are scoped to actor, operation, target and parameter digest.
- Approval is consumed at a clearly defined atomic point; retries must not create duplicate execution.
- On restart, reconcile pending proposals, approval receipts, operation journal, OS observations and audit records.
- If journal/audit integrity is uncertain, broker starts in restricted mode and rejects modifying operations.

### 9. Platform-specific identity and enforcement requirements

**Windows**
- Specify service account and logon type.
- Named-pipe DACL must restrict clients to intended principals.
- Validate client PID/session and OS token identity; PID alone is not identity.
- Protect service binary/config/data paths from untrusted modification.
- Define service recovery and privilege boundaries.

**Linux**
- Specify dedicated service account/group and required capabilities.
- Unix socket owner/mode and peer credentials must be verified.
- systemd unit hardening and filesystem permissions must be documented.
- Avoid ambient root; grant only narrowly required capabilities.
- Define service restart and privilege boundaries.

### 10. Phase 5 additional acceptance requirements

- Spoofed actor IDs and caller-supplied permission claims are rejected.
- Cross-user/process IPC access is denied on Windows and Linux.
- Changed action parameters, target, policy or grant invalidate prior approval.
- Revocation and expiry are rechecked immediately before dispatch.
- Unknown operations and malformed parameters are rejected before any OS side effect.
- No generic shell/script/command execution path exists.
- Broker crash at every lifecycle boundary never yields false success or unsafe automatic replay.
- Audit unavailable/corrupt behavior is deterministic and fail-closed for protected operations.
- Independent postcondition tests demonstrate the distinction between command completion and verified system state.

### 11. Owner decisions still open

1. Which human authentication mechanism establishes the local Owner session?
2. Which OS service account/privilege model is acceptable on Windows and Linux?
3. Is approval receipt verification server-side with durable records, cryptographically signed, or MAC-protected?
4. Which key-management/secret-store facility is available and acceptable?
5. Which read-only operations are in the initial allowlist beyond telemetry?
6. Which future modifying operations, if any, are necessary for the PFE and what rollback/verification is required?
7. What audit durability/tamper-evidence level is required before protected operations are enabled?
