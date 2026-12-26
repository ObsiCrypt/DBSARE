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
