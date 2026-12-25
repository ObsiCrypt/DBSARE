# Organization Architecture

**Status:** Approved target architecture; implementation planned  
**Parent:** ../MASTER_ARCHITECTURE.md

## 1. Authority hierarchy

- Owner: the user; ultimate administrative authority.
- CEO Agent: executive coordinator; no authority to grant permissions.
- Departments: organizational grouping of stable roles.
- Employee Agents: bounded specialists with explicit responsibilities and permissions.
- Policy/Enforcement: system authority that validates every privileged request independently of agents.

CEO is not a mandatory communication gateway. Owner can directly communicate with any active employee.

## 2. Agent identity

An Agent identity is independent of its model. It includes stable ID, name, role, department, mission, responsibilities, skills, permitted tools, permission references, context scope, lifecycle state, and audit identity.

Changing the assigned model must not change the Agent's identity, permissions, or responsibility set.

## 3. Job definition and configuration

- AGENT.md: human-readable purpose, responsibilities, boundaries, workflow, and escalation guidance.
- config.yaml: stable ID, role, department, lifecycle, and model/group assignment reference.
- tools.yaml: requested tool capabilities.
- permissions.yaml: requested scopes and policy references, not self-authorizing grants.

The policy authority validates grants. Markdown instructions and model output cannot elevate permissions.

## 4. Task handling

When directly assigned a task, an employee may execute within role and grants, ask the Owner for clarification, request assistance, consult CEO for coordination, escalate for approval, or refuse work outside scope. Delegation preserves parent task ID, actor identity, provenance, deadlines, and permission boundaries.

## 5. CEO responsibilities

CEO intakes and clarifies Owner goals, decomposes tasks, coordinates work, selects suitable employees or model groups, tracks task status, reconciles results, and escalates uncertainty or approval needs.

Creating a new employee or granting sensitive permissions requires Owner authorization. CEO may draft a proposal but cannot silently create authority.

## 6. Privacy and visibility

Agent conversations, memory, and task details are scoped. CEO does not automatically gain access to every private direct conversation. Cross-agent visibility follows explicit task sharing, organization policy, and audit rules. Owner has administrative visibility subject to the system's privacy and audit design.

## 7. Operating modes

- Single-Model: CEO model handles all supported work. Do not fabricate multiple independent model instances.
- Multi-Model: active employee agents may use dedicated or shared models.
- Hybrid: CEO coordinates and selected specialists execute subtasks.

## 8. Lifecycle

Proposed → Owner-approved → Configured → Validated → Active → Suspended/Retired.

Every change to role, permissions, model assignment, or lifecycle is versioned and audited.
