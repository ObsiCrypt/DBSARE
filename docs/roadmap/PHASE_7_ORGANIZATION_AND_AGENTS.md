# Phase 7 — Organization and Agents

**Planning status:** Engineering blueprint — documentation only  
**Authority:** `plan.md`; architecture: `docs/organization/ORGANIZATION_ARCHITECTURE.md`  
**Implementation status:** Organization and Agent runtime are documented but not implemented.

## 1. Objective

Implement DBSARE's AI organization with Owner authority, a replaceable CEO Agent, departments, and employee Agents. Agent identity and governance must remain independent of model choice.

## 2. Core invariants

- Owner is the ultimate authority.
- CEO coordinates; CEO is not a permission authority or mandatory communication gateway.
- Owner can communicate directly with any active employee.
- An Agent's identity, role, memory scope, audit identity and permissions do not change when its model changes.
- Agents may act only within externally granted permissions.
- One-model mode is first-class: one model assigned to CEO can handle all supported tasks without pretending there are independent models.
- Agents can refuse, clarify, escalate, ask peers, consult CEO, or request Owner approval.

## 3. Agent definition package

Each Agent has a stable ID and versioned definition. Human-readable `AGENT.md` describes mission, responsibilities, workflows, boundaries, escalation, and output expectations. Structured configuration records identity, department, lifecycle, model/group reference, tool capability requests, memory/context scope and concurrency. Requested permissions are references only; Policy/Enforcement grants actual authority.

## 4. Runtime components

| Component | Responsibility |
|---|---|
| Organization Registry | Departments, roles, Agent identities and versions |
| Agent Lifecycle Manager | Proposed/approved/configured/validated/active/suspended/retired |
| Agent Runtime | Execute bounded task turns against a model adapter |
| Task Manager | Task IDs, state, deadlines, parent/child links and cancellation |
| Messaging Router | Owner-to-Agent, Agent-to-Agent and CEO coordination |
| Delegation Manager | Scoped task handoff without privilege expansion |
| Context Assembler | Retrieve only authorized task/Agent context |
| Governance Service | Owner approval for creating roles and changing sensitive configuration |
| Audit Adapter | Record task, assignment, delegation and lifecycle changes |

## 5. Communication and delegation

Direct Owner-to-Employee conversations are first-class and must not require CEO mediation. CEO can receive a task and delegate to employees. Employees can request peer help or CEO coordination. Delegation must preserve parent task ID, originator, scope, deadline, evidence references and audit identity. A child task cannot acquire broader permissions than the parent grant.

Private direct conversations are not automatically visible to CEO. Cross-Agent context sharing requires explicit task sharing and policy.

## 6. Proposed project structure

```text
dbsare/
  organization/
    registry/
    departments/
    roles/
    agents/
    lifecycle/
    governance/
  agent_runtime/
    execution/
    context/
    messaging/
    delegation/
    tasks/
  agent_definitions/
    ceo/
    employees/
      <role-id>/
```

Actual directory names and MD/config format must be reconciled with the repository before coding.

## 7. Execution loop

Receive task -> authenticate actor -> validate Agent lifecycle and scope -> assemble authorized context -> resolve assigned model -> request model output -> validate structured response -> route tool/action proposals through Phase 5 -> persist task state and audit -> return result or escalation.

Agent prompts are not security boundaries. Observed evidence and tool output are labeled untrusted data. No Agent may directly invoke unrestricted shell or mutate permissions.

## 8. Test plan

Test single-model CEO operation, multiple Agents sharing one model under bounded concurrency, dedicated models, direct Owner-to-Employee communication, CEO delegation, peer assistance, cancellation, restart/recovery, stale Agent versions, private context isolation, parent/child scope inheritance, Agent refusal, model replacement without identity/permission changes, and unauthorized self-grant attempts.

## 9. Exit criteria

- [ ] Owner, CEO, departments and Agent identities persist independently of models.
- [ ] Owner can chat directly with any active employee.
- [ ] CEO can coordinate and delegate but cannot grant permissions.
- [ ] Single-Model mode works with one model assigned to CEO.
- [ ] Multi-Agent tasks preserve identity, provenance and scope.
- [ ] Context sharing and memory access are policy-scoped.
- [ ] Lifecycle and configuration changes are versioned and audited.
- [ ] All tool/action proposals pass Phase 5 policy and Rust enforcement.
- [ ] Recovery, cancellation and cross-platform tests pass.

## 10. Dependencies and handoff

Depends on Phase 5 security authority and Phase 6 model adapters. Supplies Agent/task identities to Phase 8 workforce, Phase 9 memory/reasoning, Phase 10 investigation, and Phase 11 dashboard.

## Detailed engineering specification

### 1. Structured Agent Definition

Human-readable `AGENT.md` remains the mission and operating guide. A separate versioned structured definition is authoritative for runtime configuration.

Minimum fields:
- Stable Agent ID, definition version, display name and lifecycle state.
- Agent kind: CEO, employee, specialist or system-managed service Agent.
- Department, role, responsibility tags and task classes.
- Mission reference and instruction-document digest/version.
- Model assignment reference or group preference; this is configuration, not identity.
- Requested capabilities/tools (requests only; no grants).
- Memory scope, context-sharing policy and retention profile.
- Concurrency, queue and task deadline defaults.
- Escalation rules and Owner-approval requirements.
- Creator/approver identity, timestamps and audit references.

Validation rejects unknown privilege fields, duplicate IDs, invalid references, unbounded resource settings and attempts to encode raw credentials or arbitrary executable commands.

### 2. Agent identity and configuration revisions

- Agent ID is immutable and independent of model, provider, role prompt or display name.
- Role/mission changes create a new definition revision and activation audit event.
- Model replacement changes only model assignment revision; it must not reset Agent identity, permission grants, audit history or memory ownership.
- CEO replacement is a controlled assignment/configuration change. The organization remains valid if no CEO model is available; tasks become queued/blocked rather than inventing a replacement model.
- Retiring an Agent preserves task, audit and evidence references. Reusing a retired ID is prohibited.
- Rollback restores a prior validated configuration revision, not an earlier permission state unless Owner separately approves that change.

### 3. Task, Message and Delegation contracts

**Task**
- Stable task ID, task type, objective and structured input references.
- Requester/Owner identity, assigned Agent and parent task ID.
- Required capability set, data classification and permitted context references.
- Priority, deadline, cancellation state, retry policy and idempotency key.
- Task state/revision, created/updated timestamps and audit references.
- Result reference, unresolved questions and terminal reason.

**Message**
- Message ID, conversation/task ID, sender and recipient identities.
- Message kind (instruction, clarification, progress, result, escalation or delegation request).
- Content plus classification/trust labels and referenced evidence/artifacts.
- Visibility scope, timestamp, sequence and reply/correlation reference.
- Retention policy and audit metadata.

**Delegation**
- Delegation ID, parent/child task IDs and originator.
- Target Agent/role, requested objective and explicitly shared context references.
- Inherited permission ceiling, classification and deadline.
- Policy decision and approval reference where required.
- Acceptance/rejection, dispatch, result and cancellation states.

A child task may narrow target, data and operation scope; it cannot increase privilege, widen data classification access or extend the parent deadline without a new authorized decision.

### 4. Task and delegation lifecycle

Proposed task states:
- created → validated → queued → assigned → running.
- running → awaiting_input, awaiting_approval or delegated.
- awaiting_input → queued/running after a valid response.
- awaiting_approval → queued/running only after approved decision; denial closes or returns task as blocked.
- running → completed, failed, cancelled, timed_out or outcome_unknown.
- blocked tasks require an explicit resolution event; they do not silently restart.

Proposed delegation states:
- proposed → policy_checked → accepted → dispatched → completed.
- Alternative terminal states: denied, rejected, expired, cancelled, failed or outcome_unknown.

Every transition records actor, state revision, reason, task lineage and audit correlation. Retries preserve idempotency and do not create duplicate child tasks.

### 5. Organization and CEO operating modes

**Single-Model mode**
- One registered model may be assigned to the CEO Agent.
- CEO Agent can handle all supported task categories directly within its capabilities and grants.
- Employee Agent definitions may exist as roles/workflows but must not imply independent model instances or parallel inference capacity.
- If CEO model is unavailable, the system reports unavailability; it does not silently create or select an unapproved model.

**Multi-Model mode**
- Employee Agents have explicit model/group assignments through Phase 8.
- Multiple Agents may share one model instance subject to scheduler concurrency/resource controls.
- Specialist roles do not automatically imply separate model artifacts.

**Hybrid mode**
- CEO coordinates; selected employees may use dedicated or shared model pools.
- Delegation remains optional and task-scoped.
- CEO cannot inspect private direct Owner-to-Employee conversations unless the Owner explicitly shares them.

Switching modes must preserve Agent IDs, task history, memory scopes and permissions. It changes assignment/routing configuration only.

### 6. Context and privacy boundaries

- Context assembler resolves only explicit task, Agent, department and Owner-shared references.
- Direct Owner-to-Agent conversations are private by default.
- CEO coordination receives a task brief and selected references, not the full private conversation by default.
- Peer assistance shares only a bounded task context approved by policy.
- Tool output and imported evidence are marked untrusted and cannot override Agent definition or security policy.
- Memory retrieval uses Phase 9 scope and classification controls.
- Context sent to an external model is subject to Phase 6 provider policy and data classification.

### 7. Failure and recovery matrix

| Failure | Required behavior |
|---|---|
| Agent definition invalid | Reject activation; retain prior active revision. |
| Model assignment unavailable | Queue/block task with typed reason; do not auto-select an unapproved model. |
| Agent process crashes | Recover task state; mark in-flight outcome unknown if external inference may have completed. |
| Duplicate delegation request | Idempotency key returns existing child task/delegation. |
| Parent task cancelled | Cancel child tasks where safe; record any external work that cannot be cancelled. |
| CEO unavailable | Owner can still contact employees directly; coordination tasks remain queued/blocked. |
| Context scope ambiguous | Deny context expansion and request clarification/Owner grant. |
| Stale Agent revision | Reject new task execution or require explicit migration to current validated revision. |

### 8. Phase 7 additional acceptance requirements

- Agent ID remains stable across role prompt/model/provider/CEO changes.
- Structured Agent definitions are schema-validated and versioned separately from human-readable MD.
- Owner-to-employee direct communication works without CEO mediation.
- CEO cannot approve its own actions, create grants or inspect private conversations by default.
- Delegation never expands parent scope, context visibility or deadline.
- Single-Model mode uses one real model identity and correctly handles unsupported tasks.
- Mode changes preserve task, audit, memory and permission references.
- Crash/restart and duplicate message/delegation tests are deterministic.

### 9. Owner decisions still open

1. Which structured format is canonical for Agent definitions alongside `AGENT.md`?
2. Which lifecycle changes require explicit Owner approval versus routine validation?
3. What default retention applies to direct Owner-Agent conversations and task messages?
4. Which roles/departments exist in the first usable organization, and which are examples only?
5. What context can CEO receive from employee tasks by default?
6. Which task classes may execute in Single-Model mode versus requiring a tested specialist capability?
