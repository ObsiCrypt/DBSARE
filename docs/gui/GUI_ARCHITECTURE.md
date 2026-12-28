# GUI Architecture

**Canonical target architecture:** ../MASTER_ARCHITECTURE.md  
**Status:** Planned; current GUI boundary/static dashboard is not a production UI.

The GUI consumes state and capabilities exposed by the DBSARE application APIs. It is not a separate brain and must not bypass policy, permissions, approval, or the Rust enforcement broker.

## Planned views

- System Overview.
- Organization, Departments, CEO, and Employees.
- Agent Workspace and direct Owner-to-Employee conversations.
- Task delegation and execution status.
- Providers, Models, Runtimes, Capabilities.
- Model Groups and Assignments.
- Tools, Permissions, and Approval Queue.
- Hosts, Services, Telemetry, Evidence, Alerts, Investigations.
- Brain / Knowledge Graph.
- Timeline and Reports.
- Usage, Tokens, Latency, Errors, Costs, Budgets.
- CPU, RAM, GPU, VRAM, queues, and local model processes.
- Security, Audit, Platform Health, Configuration.
- CLI and Voice configuration.

## Interaction rules

- GUI actions call authorized application APIs.
- Visibility does not imply permission.
- Sensitive actions show scope and approval requirements.
- Secret values are write-only or masked after storage.
- Provider-reported, estimated, invoice-confirmed, and unknown costs are distinct.
- Unsupported platform capabilities are shown explicitly.
