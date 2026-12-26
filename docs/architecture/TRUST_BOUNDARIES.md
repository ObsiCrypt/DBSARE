# Trust Boundaries

**Canonical target architecture:** ../MASTER_ARCHITECTURE.md

## Boundary 1 — Owner ↔ Interaction Layer
Authenticate the user and preserve explicit intent. UI state does not grant permission.

## Boundary 2 — Owner ↔ Agents
Owner may communicate with CEO or directly with an employee. Direct conversations and task context are scoped. CEO does not automatically receive all private employee conversations.

## Boundary 3 — External Observations ↔ Evidence Layer
Logs, scan results, DNS data, banners, filenames, packet-derived text, imported reports, and tool output are untrusted data.

## Boundary 4 — Evidence ↔ Reasoning
Only validated structured context should enter reasoning workflows, with provenance and sensitivity retained. Evidence does not automatically establish a conclusion.

## Boundary 5 — Model ↔ DBSARE Application
Models are untrusted replaceable inference providers. Their outputs require schema validation and cannot change system policy, permissions, or identity.

## Boundary 6 — Agent ↔ Tools
Agent tool access is explicitly scoped. Delegation cannot expand the caller's permissions.

## Boundary 7 — Python Application ↔ Rust Enforcement
Python submits structured requests. Rust verifies peer identity, request integrity, scope, policy, and approvals before privileged execution. IPC is not authorization.

## Boundary 8 — Enforcement ↔ Windows/Linux
Operations are allowlisted, bounded, validated, and audited. Unsupported capabilities fail explicitly. No unrestricted shell.

## Boundary 9 — Secrets and Providers
Credentials are isolated from Agent context and logs. Provider data handling follows configured sensitivity policy.

No boundary may be bypassed merely because an LLM or CEO requested it.
