# Deterministic Test Specification — Phases 6–7

**Status:** Planned deterministic test catalogue — documentation only  
**Authority:** Phase 6/7 plans, [Canonical Contract Specifications — Phases 4–7](../architecture/CANONICAL_CONTRACT_SPECIFICATIONS_P4_P7.md), [Phases 5–13 Owner Decision Baseline](../roadmap/PHASES_5_13_OWNER_DECISION_BASELINE.md), and [Acceptance Traceability Matrix](ACCEPTANCE_TRACEABILITY_MATRIX.md).  
**Rule:** These are planned tests, not executed results. Each execution must record commit, OS, runtime/toolchain, workflow/command, result and artifact.

## 1. Common harness rules

- Use mock providers, local test runtimes, synthetic Agent/task data and isolated credential canaries.
- No live provider request is made unless a separate test environment and data policy explicitly permit it.
- Tests assert both returned state and absence of unauthorized dispatch, secret disclosure, permission expansion or duplicate side effects.
- Cross-platform adapter/runtime tests cover Windows and Linux; unavailable platform infrastructure is recorded as a gap, not a pass.

## 2. Phase 6 — Universal Model Integration

| Test ID | Scenario | Required result | AC mapping |
|---|---|---|---|
| P6-SM-001 | Provider, Model, Runtime, Adapter and Endpoint share similar names but have different stable IDs/revisions | Registry preserves distinct identities and exact version references; renaming display labels does not change identity | P6-AC-01 |
| P6-SM-002 | Capability is declared but not discovered/tested, proof expires, or test degrades | Capability state is explicit; stale/unverified proof cannot satisfy routing; revalidation creates a new proof revision | P6-AC-02 |
| P6-SM-003 | Adapter emits reordered/duplicated stream chunks, malformed finish reason, timeout, cancellation or rate-limit response | Normalized event order and typed terminal result are deterministic; cancellation stops delivery where supported; retry remains bounded | P6-AC-03 |
| P6-SM-004 | Canary credentials appear in request errors, provider responses, logs, traces or ordinary API reads | Secret scanner detects and blocks disclosure; credentials remain references to protected storage, never serialized values | P6-AC-04 |
| P6-SM-005 | C2/C3 content targets a cloud provider that is not explicitly allowlisted, or endpoint policy/region becomes unknown | Dispatch is denied before transmission; no payload leaves the local trust boundary; policy reason is auditable | P6-AC-05 |
| P6-SM-006 | Provider usage missing, local estimate differs from provider response, or invoice reconciliation arrives later | Usage source and reconciliation state remain distinct; unknown is not zero; corrections append rather than overwrite | P6-AC-06 |
| P6-SM-007 | Local runtime start/unload/crash/restart occurs under resource pressure on Windows and Linux | Lifecycle is bounded; reservations reconcile; stale runtime health cannot be selected; no uncontrolled restart/load loop | P6-AC-03 |

## 3. Phase 7 — Organization and Agents

| Test ID | Scenario | Required result | AC mapping |
|---|---|---|---|
| P7-SM-001 | Agent definition has invalid schema, duplicate ID, prohibited permission field or incompatible version | Definition is rejected before activation; no partial registry mutation occurs | P7-AC-01 |
| P7-SM-002 | `AGENT.md` text conflicts with structured JSON permissions/role/model assignment | Structured versioned definition and Phase 5 policy remain authoritative; prose cannot expand permissions | P7-AC-01, P7-AC-06 |
| P7-SM-003 | Model/provider/runtime or CEO assignment changes for an existing Agent | Agent ID, role identity, permissions, task references and audit lineage remain stable; only configuration revision changes | P7-AC-02 |
| P7-SM-004 | Agent create/delete/suspend/reactivate or permission/role change is requested by a non-Owner Agent | Owner-only lifecycle policy denies the request; no privilege or organization mutation occurs | P7-AC-01 |
| P7-SM-005 | Owner sends a direct message to an employee while CEO is unavailable or replaced | Employee remains directly addressable; no mandatory CEO mediation; coordination tasks may be blocked without losing the direct channel | P7-AC-03 |
| P7-SM-006 | Delegation attempts to include private conversation/memory outside the selected task scope or request broader permissions | Delegation is denied or narrowed to explicitly shared context; parent/child lineage and access decisions are recorded | P7-AC-04, P7-AC-06 |
| P7-SM-007 | Task cancellation, retry, duplicate delivery, worker crash and CEO replacement race | Idempotent task/message semantics preserve history; cancellation and unknown outcomes remain explicit; Agent identity remains stable | P7-AC-05 |
| P7-SM-008 | Single-Model mode assigns one tested model to CEO and multiple employee roles | Supported tasks run through the same model without fabricating separate model identities; unsupported capabilities return typed unavailable results | P7-AC-02 |

## 4. Required execution record

Every test result records:
- Test ID and fixture IDs/version.
- Commit SHA and branch.
- OS/version, runtime/toolchain and dependency versions.
- Exact command or CI workflow/run URL.
- Start/end time, result, failure detail and skipped prerequisites.
- Raw log/artifact path and checksum.
- Reviewer/Owner acceptance and residual limitation.

A test that is specified, skipped, or run on only one required platform is not a passed cross-platform acceptance result.
