# System Architecture

**Canonical target architecture:** ../MASTER_ARCHITECTURE.md  
**Status:** Existing subsystem overview; target design is maintained in the Master Architecture.

DBSARE is a Windows + Linux evidence-grounded AI Cyber Defense Engineer. It combines native platform telemetry, evidence, environment modeling, Brain, Memory, reasoning, investigation, organization/agents, universal model integration, policy-controlled actions, and audit.

## Logical layers

1. **Interaction:** GUI, CLI, Voice.
2. **Python Application and Intelligence:** Core orchestration, Organization, Agents, model integration, Brain, Memory, Reasoning, Investigation, Cybersecurity analysis, reporting.
3. **Rust System and Enforcement:** native Windows/Linux adapters, high-throughput event processing, resource supervision, final authorization enforcement, and bounded execution where justified.
4. **Shared Contracts:** versioned event, evidence, task, model, permission, action, audit, and health schemas.
5. **Persistence:** evidence, Brain, Memory, organization state, model configuration, sessions, and audit with separate lifecycle policies.

## Master flow

~~~text
Owner / User
 → GUI / CLI / Voice
 → Python DBSARE Core
 → Organization / Agents / Cybersecurity Intelligence
 → Evidence / Brain / Memory / Reasoning / Investigation
 → Action Proposal
 → Policy and Approval
 → Rust Enforcement Broker
 → Windows or Linux
 → Verification / Audit / Validated Memory
~~~

Telemetry follows the reverse direction: native platform adapters collect observations, normalize them to shared contracts, and feed the evidence pipeline.

## Architectural invariants

- Models are replaceable and never own system state or authority.
- Evidence retains provenance; observations are not automatically conclusions.
- Brain and Memory are separate.
- CEO coordinates but is not a security authority or mandatory communication gateway.
- Owner can directly communicate with an active employee.
- Python proposes; Rust enforcement authorizes and executes privileged operations.
- Windows and Linux adapters share normalized contracts.
- No unrestricted autonomous shell.
- GitHub is the sole source of truth for implementation status.

For language allocation, organization, model integration, security, dashboard, and roadmap details, use docs/MASTER_ARCHITECTURE.md and plan.md.
