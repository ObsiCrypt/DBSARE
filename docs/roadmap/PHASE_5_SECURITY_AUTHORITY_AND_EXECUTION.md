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

## 11. Dependencies and handoff

Depends on Phases 1–2 contracts/IPC and Phase 4 evidence/audit foundations. Establishes the authority boundary required by Phases 7–12. No later Agent, model, dashboard, or lab component may bypass this broker.
