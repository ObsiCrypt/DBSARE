# Phase 11 — Dashboard and Interfaces

**Planning status:** Engineering blueprint — documentation only  
**Authority:** `plan.md`; references: `docs/dashboard/`, `docs/gui/`, `docs/cli/`, `docs/voice/`

## Objective
Provide a unified desktop-first dashboard, CLI and optional voice interface over the same authenticated Core APIs. Interfaces present state and request actions; they do not own business logic, permissions, reasoning or system state.

## Dashboard information architecture
1. Overview: platform health, telemetry, agents, models, tasks and incidents.
2. Organization: CEO, departments, employees, roles and lifecycle.
3. Agent Workspace: direct Owner-to-Agent conversations, task delegation and results.
4. Providers/Models/Runtimes: configuration, capabilities, health and credential status.
5. Model Workforce: groups, assignments, routing and fallback.
6. Tools/Permissions: capability catalog, requests, grants and approval queue.
7. Cyber Defense: hosts, services, alerts, evidence, Brain and investigations.
8. Tasks/Execution: task tree, action proposals, approvals and verification.
9. Usage/Analytics: tokens, latency, throughput, failures and model evaluation.
10. Cost/Budgets: provider/model/Agent/department budgets and provenance-aware cost.
11. Resources: CPU, RAM, GPU, VRAM, disk, queues and local model processes.
12. Security/Audit: access, policy decisions, approvals, execution and integrity.
13. Settings: platform, storage, privacy, retention, notifications and interface preferences.

## Interface/API architecture
Frontend technology remains an ADR decision after requirements and prototype comparison. Backend APIs expose typed schemas, pagination, filtering, server-side authorization, idempotency for state changes, cancellation, event updates and version negotiation. UI state is a projection of Core state, never an authority source.

CLI commands use the same service layer and policy path. Voice is an optional speech-to-text/intent/response/text-to-speech adapter; voice recognition must not bypass confirmation or approval.

## Security and privacy
- Authenticate sessions and enforce role/scope on every API request.
- UI visibility never implies permission.
- Sensitive operations display target, scope, consequence and approval requirement.
- Secrets are write-only or masked after save.
- Protect against CSRF/XSS/injection and unsafe uploads where applicable.
- Do not expose private Agent context or chain-of-thought.
- Record audit events for configuration and action requests.
- Rate-limit and bound uploads, queries, streaming and session lifetime.

## Proposed project structure
```text
dbsare/{api/{auth,schemas,routes,events},dashboard/{frontend,state,views},cli,voice/{stt,intent,tts}}/
tests/{api,dashboard,cli,voice,accessibility}/
```

## Technology selection
Compare frontend frameworks, API framework, event transport and desktop packaging against Windows/Linux support, accessibility, security maintenance, memory use, offline behavior, packaging and ecosystem stability. Do not select a framework solely for popularity. Voice STT/TTS providers must be replaceable and privacy-aware.

## Test plan
API contract and authorization tests; GUI component/state tests; end-to-end flows; direct Owner-to-Employee messaging; approval visibility; secret masking; keyboard navigation/accessibility; responsive layouts; session expiry; malicious input; rate limits; CLI parity; voice ambiguity and confirmation; and proof that interfaces cannot bypass Phase 5.

## Exit criteria
- [ ] Dashboard covers approved management and cyber-defense views.
- [ ] GUI, CLI and voice use shared Core APIs and state.
- [ ] Backend authorization applies to every operation.
- [ ] Owner-to-Agent direct communication and CEO delegation are represented correctly.
- [ ] Model, token, cost and hardware metrics show provenance and Unknown states.
- [ ] Secrets are never returned in ordinary reads or logs.
- [ ] Accessible, secure and cross-platform end-to-end tests pass.
- [ ] UI cannot bypass Rust enforcement or approval requirements.

## Dependencies
Depends on Phases 4–10 service contracts, especially Phase 5 authority, Phase 7 organization and Phase 8 workforce. Phase 12 uses the dashboard/API for end-to-end workflows.

## Detailed engineering specification

### 1. Core API contract domains

The API is the only supported application-facing service boundary. Exact transport and framework remain an ADR decision, but the contract must cover:

- Session/authentication: establish, renew, revoke and inspect current principal.
- Organization: list/read Agent definitions and request approved lifecycle changes.
- Conversations: create/read/send messages with explicit visibility scope.
- Tasks: create, inspect, cancel, retry where safe, delegate and retrieve results.
- Models/workforce: providers, models, runtimes, capability proofs, groups, assignments and routing history.
- Evidence/Environment: bounded search, entity detail, evidence provenance and export request.
- Investigation: cases, timeline, hypotheses, evidence requests, findings and reports.
- Security: grants, policy decisions, approval requests, receipts status and action outcomes (never secret values).
- Resources/usage: host snapshots, queue state, tokens, latency and cost provenance.
- Audit/health: authorized event queries, service readiness and integrity status.

Every operation has an API version, authenticated principal, authorization scope, bounded query/body size, pagination limits, timeout, error envelope and audit policy.

### 2. Read and write semantics

- Reads are scoped by authenticated Owner/Agent/service identity and classification.
- A read permission does not imply permission to request an action.
- Mutations use explicit command semantics and idempotency keys.
- Long-running operations return task/request IDs and expose status; clients do not hold unbounded synchronous requests.
- Cancellation is a command with a result state, not proof that external work stopped.
- Optimistic concurrency uses entity revision/ETag or equivalent; stale writes return conflict.
- Pagination is stable and bounded; cursors must not leak cross-scope data.
- Errors expose stable codes and safe messages; internal stack traces and secrets are never returned.

### 3. Event/update channel

The dashboard needs timely updates without making the UI authoritative.

An event envelope should include:
- Event ID, schema version, sequence/cursor and event type.
- Tenant/Owner scope and visibility classification.
- Entity type/ID and revision.
- Event timestamp, correlation ID and causation reference.
- Payload reference or bounded projection, not unrestricted raw object dumps.

The transport (WebSocket, server-sent events, local IPC bridge or polling) remains open until an ADR compares reconnect behavior, Windows/Linux packaging, offline support, authentication and resource use.

Clients must handle reconnect, missed events, duplicate delivery and stale sequence by fetching an authorized snapshot. Sensitive event streams are scoped server-side and reauthorized on reconnect.

### 4. Session, local exposure and browser security

- Define whether dashboard binds only to loopback, a named local IPC bridge or an explicitly configured network interface.
- Remote/LAN exposure is disabled by default unless separately designed and Owner-enabled.
- Session credentials use secure platform storage and are never embedded in URLs or logs.
- Apply CSRF/origin protections where cookie/browser sessions are used; apply strict CORS and content security policy as relevant.
- Validate uploads, content types, file sizes and filenames; imported content remains untrusted.
- Session expiry/revocation is enforced server-side; UI logout alone is insufficient.
- Rate-limit authentication, search, export, event subscriptions and long-running task creation.

### 5. Dashboard read models and freshness

Each dashboard metric declares:
- Source service and source timestamp.
- Unit and aggregation window.
- Freshness/TTL and stale/unknown state.
- Whether value is measured, provider-reported, estimated or derived.
- Classification and required permission.
- Aggregation semantics and sampling loss where applicable.

CPU/RAM/GPU/VRAM, token usage, cost and model health must not be displayed as precise current facts if their source is stale or unavailable. Unknown remains visible as Unknown, not zero.

### 6. Interface behavior and workflows

Required workflows:
- Owner overview and platform health.
- Direct Owner-to-employee conversation independent of CEO.
- CEO coordination and task delegation with visible parent/child lineage.
- Agent/model assignment and model replacement with identity invariance.
- Approval inbox showing exact action/target/parameters and risk context.
- Evidence provenance and investigation timeline.
- Model/provider/runtime configuration with credential masking.
- Usage/cost and resource monitoring with provenance.
- Audit/security review and export workflow.

Every sensitive mutation presents what will change, target, scope, consequences and approval requirements. The UI must not transform a model suggestion into an action without explicit policy authorization.

### 7. CLI and voice parity

- CLI is a thin API client; it cannot implement a separate privileged path.
- CLI output redacts secrets and respects classification.
- Voice input is treated as an untrusted request/transcription.
- Before a sensitive action, present a normalized confirmation of operation, target and parameters through the same Phase 5 workflow.
- Low-confidence or ambiguous transcription triggers clarification, not best-guess execution.
- Voice cannot confirm an approval on behalf of the authenticated Owner unless a separately approved strong authentication design supports it.

### 8. Accessibility, offline and resource constraints

- Define keyboard-only navigation, visible focus, semantic labels, contrast and screen-reader behavior.
- All critical workflows must remain usable without animation or pointer-only interaction.
- Offline mode shows last-updated timestamps and clearly marks stale state; it cannot queue sensitive commands for later silent execution.
- Frontend bundle, background refresh, event volume and memory usage must be bounded for the target laptop.
- Large evidence/report views use pagination and explicit export rather than loading unbounded datasets.

### 9. Failure and recovery matrix

| Failure | Required behavior |
|---|---|
| API unavailable | UI enters read-only/offline state using last safe snapshot and marks it stale. |
| Event stream disconnects | Reconnect with bounded backoff, then fetch authorized snapshot and cursor. |
| Session expires | Stop protected requests, clear local sensitive state and require reauthentication. |
| Stale revision mutation | Return conflict and require refresh/review; never silently overwrite. |
| Permission revoked during session | Reauthorize each sensitive request; hide/reject newly inaccessible data. |
| Browser/client cache contains stale secret-bearing state | Do not cache secret values; clear scoped sensitive projections on logout/revocation. |
| Voice transcription ambiguous | Ask for clarification; do not submit action proposal. |
| External provider/service unavailable | Display typed degraded/unknown status without fabricating metrics. |

### 10. Phase 11 additional acceptance requirements

- GUI, CLI and Voice use the same authenticated API and authorization semantics.
- Loopback/local exposure is default; remote exposure requires a separate explicit decision.
- Direct Owner-to-Agent communication works without CEO mediation.
- Every metric displays source, unit, timestamp/freshness and provenance.
- Reconnect and pagination cannot leak cross-scope data or omit events silently.
- Session revocation and permission changes take effect server-side.
- Accessibility and constrained-hardware budgets are measured and reviewed.
- UI, CLI and Voice cannot bypass Phase 5 policy/broker enforcement.

### 11. Owner decisions still open

1. Which frontend framework and desktop packaging approach best fit Windows/Linux and laptop constraints?
2. Which API transport and event update channel are selected?
3. Should the dashboard be local-only by default with no LAN access, or is optional authenticated LAN access required?
4. Which authentication method establishes the Owner session?
5. Which accessibility target/standard is required for the PFE?
6. Which voice STT/TTS components are local versus cloud, and what data classes may be transmitted?
7. What offline read-only functionality is required?
