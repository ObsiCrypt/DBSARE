# Phase 1 — Shared Foundation Preparation

**Status:** Complete — all acceptance criteria passed on 2026-12-25.  
**Authority:** `../../plan.md` and `../MASTER_ARCHITECTURE.md`  
**Target platforms:** Windows and Linux  
**Language allocation:** Rust infrastructure + Python application foundation  
**Branch:** `phase-1/shared-foundation`

This document defines Phase 1 scope and acceptance criteria. Implementation evidence is tracked in `PHASE_1_IMPLEMENTATION_STATUS.md`; the root `plan.md` remains the execution authority.

## 1. Objective

Establish the smallest reliable shared engineering foundation that every later DBSARE phase can reuse:

- Reproducible Python and Rust build/test conventions.
- Validated, layered configuration.
- Stable identifiers and cross-component correlation context.
- Structured operational logging with security-aware redaction.
- Versioned, validated shared data envelopes.
- Common health, readiness, and error models.
- Explicit application/runtime lifecycle and safe shutdown.
- CI evidence for both target operating systems.

The foundation must remain small. Do not introduce a framework or dependency unless it closes a documented gap and is justified by a testable requirement.

## 2. Existing repository baseline — reuse before adding

| Existing asset | Current behavior | Phase 1 gap |
|---|---|---|
| `pyproject.toml` | Python package metadata, Python >=3.10, pytest dev extra and pytest configuration | Reproducible lint/type/test conventions; pinned or bounded tool policy; CI expansion as justified |
| `dbsare/config.py` | Minimal frozen dataclass with data directory and mode from environment | Typed validation, documented precedence, path handling, safe defaults, actionable configuration errors |
| `dbsare/audit.py` | Small immutable audit event with actor/event/target/result/timestamp | Correlation IDs, schema version, validation, sensitive-field policy, separation of audit from diagnostic logs |
| `dbsare/health.py` | Python/platform/architecture report | Cross-platform health/readiness model, component checks, capability reporting, stable schema |
| `dbsare/service.py` | Boolean running state with start/stop | Lifecycle states, idempotent transitions, failure handling, graceful shutdown hooks |
| `dbsare/core.py` | Constructs current subsystems and in-memory audit list | Explicit lifecycle/config injection and correlation context; avoid broad core rewrite |
| `dbsare/evidence.py` | Evidence has UUID, timestamp, canonical digest and integrity checks | Shared schema version and cross-language-compatible identifier/metadata rules |

These are foundations, not production-complete subsystems. Phase 1 must preserve behavior unless a scoped change is justified by tests.

## 3. Work packages

### P1.1 — Baseline inventory and build conventions

1. Record the current Python package/install/test behavior.
2. Define supported Python versions and the CI matrix policy.
3. Define formatting, linting, type-checking, and test commands; add tools only when selected and configured.
4. Establish a Rust workspace location and toolchain policy only after checking repository layout and Windows/Linux CI constraints.
5. Define reproducible developer and CI setup instructions.
6. Keep Python and Rust checks independently runnable, then add a single CI orchestration path.

**Deliverable:** documented build/test contract and CI checks with exact commands.

### P1.2 — Configuration contract

Define:
- Configuration schema and validation behavior.
- Precedence between defaults, configuration file, environment variables, and explicit constructor overrides.
- Portable data/config/cache directory resolution for Windows and Linux.
- Safe defaults, especially observe-only mode.
- Startup failure behavior for invalid or contradictory settings.
- Secret-handling rules: secrets must not be placed in ordinary configuration files, prompts, source control, or diagnostic logs.

Do not silently accept unknown security-sensitive settings. Do not add a secrets manager in Phase 1.

**Deliverable:** validated configuration object, documented precedence, and tests for valid, invalid, missing, and platform-specific values.

### P1.3 — Identifiers and correlation context

Define a language-neutral identifier contract for:
- request/correlation;
- evidence;
- investigation;
- task/agent (future use);
- audit event;
- action proposal/result (future use).

Requirements:
- IDs are opaque strings at public boundaries.
- Generation and validation rules are explicit.
- IDs are not authorization tokens or secrets.
- Correlation context can flow through Python calls and later Rust/Python messages.
- Parent/child relationships are explicit rather than inferred from log text.

**Decision gate:** select the identifier format and generation strategy in an ADR after checking Python 3.10 compatibility, Rust support, sortability needs, and dependency cost. Do not assume UUIDv7 is available in the Python standard library.

**Deliverable:** shared ID contract, Python implementation, Rust-compatible test vectors, and propagation tests.

### P1.4 — Structured logging and audit separation

Define operational log events with:
- timestamp;
- severity;
- component;
- event name;
- request/correlation ID when available;
- actor identity only where appropriate;
- outcome and bounded diagnostic context.

Requirements:
- Structured output suitable for local files and future dashboard ingestion.
- Redaction/omission of credentials, tokens, secrets, and sensitive payloads.
- Untrusted telemetry and model output must be bounded and marked as data.
- Diagnostic logs are not a replacement for tamper-resistant security audit records.
- Logging failure must not silently authorize or execute an action.

**Decision gate:** evaluate standard-library logging with a small JSON formatter against an additional dependency. Keep the initial choice minimal.

**Deliverable:** logging contract, redaction tests, correlation propagation, and documented audit/log distinction.

### P1.5 — Versioned shared schemas

Define the selected Phase 1 v1 contracts, not the entire future DBSARE domain model:
- Error Envelope v1 — Python and Rust implementations share one fixture.
- Audit Event v1 — Python and Rust implementations share one fixture.
- Health Report v1 — Python process-health producer and JSON Schema validation.

Platform capability, common metadata, and telemetry/evidence-reference envelopes are deferred until their producing subsystems are introduced. Health remains Python-produced until a Rust service-health producer exists.

Each schema must define:
- schema name and version;
- required/optional fields;
- field types and bounds;
- timestamp format;
- identifier semantics;
- provenance/source;
- sensitivity classification where applicable;
- unknown-field and unsupported-version behavior.

**Decision:** ADR-013 selects JSON Schema Draft 2020-12 for the initial contracts. IPC transport remains a Phase 2 decision. Selected Phase 1 envelopes are Error v1 and Audit Event v1 across both languages, plus Python Health Report v1.

**Deliverable:** versioned schema files or an explicitly selected equivalent, valid/invalid fixtures, and Python validation tests.

### P1.6 — Health, errors, and lifecycle

Define:
- liveness versus readiness;
- component health states and degraded state;
- platform capability versus component health;
- stable error categories and safe public error messages;
- internal diagnostic details kept out of user-facing responses;
- service lifecycle states and legal transitions;
- startup ordering, partial-start failure, idempotent stop, and graceful shutdown.

Do not make health status imply that a privileged operation is authorized. Health and policy are separate domains.

**Deliverable:** common health/error contracts, lifecycle state model, and transition/failure tests.

## 4. Recommended implementation sequence

1. Baseline inventory and decisions (P1.1).
2. Identifier and correlation contract (P1.3).
3. Schema/versioning decision and fixtures (P1.5).
4. Configuration validation (P1.2).
5. Structured logging and redaction (P1.4).
6. Health/error contracts and lifecycle (P1.6).
7. Integrate the minimum required contracts into Core without rewriting subsystems.
8. Add Rust workspace conventions and Rust-side contract fixtures/build checks when the shared contract baseline is stable.
9. Run the full Python and Rust CI matrix and record evidence against the exact commit.

The sequence may be adjusted only when a dependency or test demonstrates a better order.

## 5. Acceptance criteria

Phase 1 is complete only when all applicable criteria are met and evidence is recorded in the repository:

- [x] Python package installs on Windows and Linux with pinned development dependencies.
- [x] Rust workspace builds on Windows and Linux with pinned Rust 1.85.0.
- [x] CI runs Python tests and Rust checks on both target operating systems.
- [x] Configuration precedence and validation are explicit and tested; configuration-file loading is deliberately deferred.
- [x] IDs are generated and propagated across Python; canonical UUIDv4 validation is shared with Rust.
- [x] Selected shared schemas are versioned and reject malformed or unsupported security-sensitive inputs.
- [ ] Rust/Python contract fixtures agree for selected Error and Audit Event v1 envelopes; Python validates the Error, Health, and Audit JSON Schemas.
- [x] Structured logs are machine-readable and field/message redaction tests pass.
- [x] Audit events remain distinct from diagnostic logs.
- [x] Health/readiness and error envelopes have stable semantics.
- [x] Runtime lifecycle handles repeated start/stop, partial startup failure, and Core-managed resources safely.
- [x] Existing Python foundation behavior has regression coverage; no blanket rewrite occurred.
- [x] Documentation and `docs/roadmap/PHASE_STATUS.md` reflect exact implemented and validated scope.

A green CI run is necessary but not sufficient: acceptance also requires contract review and recorded evidence.

## 6. Explicitly out of scope

- Native Windows/Linux telemetry collectors — Phase 3.
- Rust/Python IPC transport and authenticated peer communication — Phase 2.
- Privileged execution broker and approval service — Phase 5.
- Universal model/provider/runtime registry — Phase 6.
- Organization Engine, CEO/Employee Agents — Phase 7.
- Model workforce, routing and budgets — Phase 8.
- Production dashboard, voice adapters, or cyber lab.
- Rewriting stable Python modules in Rust.
- Enabling modifying OS actions.

## 7. Decisions resolved by ADR-013

1. Rust workspace placement and minimum supported Rust toolchain.
2. Identifier format and generation strategy.
3. Schema technology and compatibility policy.
4. Structured logging implementation and output format.
5. Configuration file format and portable directory policy.
6. Error taxonomy and public/internal error boundary.
7. CI matrix scope and toolchain pinning policy.

Each decision must be supported by repository constraints and recorded in the decision register before it becomes a binding implementation choice.

## 8. Security invariants

- Default mode remains observe-only.
- Configuration cannot grant authority.
- IDs and correlation metadata are not credentials.
- Logs and schemas must not leak secrets.
- Untrusted telemetry/model/tool output remains data, never instructions or authorization.
- Unknown or malformed privileged-operation fields fail closed.
- Phase 1 does not enable modifying actions; the future Rust enforcement broker remains the final authority.
