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
