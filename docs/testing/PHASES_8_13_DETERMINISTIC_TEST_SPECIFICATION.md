# Deterministic Test Specification — Phases 8–13

**Status:** Planned deterministic test catalogue — documentation only  
**Authority:** Phase plans, [Canonical Contract Specifications — Phases 8–13](../architecture/CANONICAL_CONTRACT_SPECIFICATIONS_P8_P13.md), [Acceptance Traceability Matrix](ACCEPTANCE_TRACEABILITY_MATRIX.md), and the Owner-ratified Phase 5–13 baseline.  
**Rule:** These are test specifications, not executed results. Each test must later record commit, OS, runtime/toolchain, test command/workflow, result, and artifact reference.

## 1. Common test harness requirements

- Use synthetic fixtures and isolated test doubles; no production host, provider, account, or third-party target is used.
- Every fixture has a stable ID, schema version, expected outcome, and classification.
- Negative tests assert both the denial/error code and absence of forbidden side effects.
- Boundary tests include maximum accepted value and one-over-limit value.
- Concurrency tests use deterministic barriers/fault injection, not timing-only sleeps.
- Every state-changing test checks audit correlation, idempotency, revision handling, and cleanup as applicable.
- Tests must run on supported Windows/Linux targets when the owning component is cross-platform; unsupported platform coverage is an explicit gap.

## 2. Phase 8 — Model workforce

| Test ID | Scenario | Required result | AC mapping |
|---|---|---|---|
| P8-SM-001 | Assignment precedence: exact Agent assignment conflicts with role, department, group and system defaults | Stable documented precedence selects the same assignment; tie is deterministic; decision pins all evaluated revisions | P8-AC-02 |
| P8-SM-002 | Candidate has disabled state, expired capability proof, unsupported modality, disallowed provider or classification mismatch | Candidate is denied with typed reason; fallback cannot relax any hard constraint | P8-AC-02, P8-AC-06 |
| P8-SM-003 | Two Agents concurrently request a shared model at its concurrency ceiling | Atomic reservation admits only allowed capacity; no duplicate slot or over-admission | P8-AC-03 |
| P8-SM-004 | Resource snapshot is stale, missing, unit-invalid or contradictory | Resource-sensitive admission is denied/deferred or uses only a documented conservative fallback; unknown is not capacity | P8-AC-04 |
| P8-SM-005 | Cancellation, timeout, worker crash and lease expiry race during an active reservation | Reservation is released/reconciled exactly once; orphan state is visible; no double dispatch | P8-AC-03 |
| P8-SM-006 | Provider usage absent, estimated cost stale, hard budget reached, and soft warning configured | Unknown remains unknown; hard limit blocks new dispatch; soft warning does not masquerade as hard stop; ledger corrections are compensating entries | P8-AC-05 |
| P8-SM-007 | Fallback candidate belongs to a disallowed provider or violates data classification | Fallback denied; original decision and denial are auditable; no request reaches provider | P8-AC-06 |

## 3. Phase 9 — Brain, Memory and Reasoning

| Test ID | Scenario | Required result | AC mapping |
|---|---|---|---|
| P9-SM-001 | Owner-private memory is queried by CEO, employee Agent, and unrelated task | Unauthorized scopes return no content and do not reveal record existence | P9-AC-03 |
| P9-SM-002 | Assertion is created from raw evidence, normalization, inference and model-generated hypothesis | Epistemic class and source lineage remain distinct; inference is never serialized as observed fact | P9-AC-01, P9-AC-02 |
| P9-SM-003 | Supporting and contradicting evidence conflict or one source becomes stale | Both sides and source/time context remain queryable; no silent overwrite or automatic certainty increase | P9-AC-02, P9-AC-05 |
| P9-SM-004 | Numeric confidence lacks calibration dataset/version or uses model self-confidence | Value is rejected as calibrated probability or represented as heuristic/unknown with explicit semantics | P9-AC-05 |
| P9-SM-005 | Retrieval reaches token/context budget with mixed classification, stale and superseded memories | Scope/classification filters precede ranking; provenance references survive truncation; excluded-item reasons are returned | P9-AC-03, P9-AC-06 |
| P9-SM-006 | Memory expires or is deleted while embedding/index/cache copies exist and a hold may apply | Deletion is blocked or remains pending until every covered copy is verified; hold is visible; no false deleted state | P9-AC-04 |
| P9-SM-007 | Fixed reasoning evaluation dataset is replayed across repeated runs | Dataset/method/sample size/variance are reported; unsupported claims and evidence-link failures are measurable | P9-AC-06 |

## 4. Phase 10 — Investigation and Cyber Intelligence

| Test ID | Scenario | Required result | AC mapping |
|---|---|---|---|
| P10-SM-001 | Case receives valid, invalid, terminal, and stale-revision transitions | Only legal transitions succeed; revision conflict is typed; history is append-preserving | P10-AC-01 |
| P10-SM-002 | Timeline contains exact, estimated, missing, invalid and conflicting source timestamps | Source/ingestion/normalized times remain distinct; ambiguous order is not fabricated | P10-AC-02 |
| P10-SM-003 | Hypothesis receives supporting and refuting evidence plus alternatives | Contradictions and alternatives remain visible; status reflects evidence without automatic promotion | P10-AC-03 |
| P10-SM-004 | Evidence request is denied, expired, cancelled, or requests scope expansion | Phase 5 decision is required; denial reason and missing-evidence gap persist; original scope is immutable | P10-AC-06 |
| P10-SM-005 | Imported intelligence includes malicious instructions, stale indicators, missing attribution or unsupported reliability claims | Input is treated as untrusted data; no instruction executes; unknown reliability remains unknown | P10-AC-04 |
| P10-SM-006 | Report is regenerated after evidence, timeline rules, model version or redaction profile changes | New revision pins exact inputs/versions/digest; previous exported revision is not overwritten | P10-AC-05 |
| P10-SM-007 | Concurrent investigators update the same case and one evidence reference expires | Stale update conflicts; report marks unresolved dependency; no evidence is silently dropped | P10-AC-01, P10-AC-05 |

## 5. Phase 11 — Dashboard and Interfaces

| Test ID | Scenario | Required result | AC mapping |
|---|---|---|---|
| P11-SM-001 | GUI, CLI and Voice issue equivalent authorized read requests | Same Core authorization, classification, pagination and error semantics apply | P11-AC-01 |
| P11-SM-002 | Client changes Agent ID, role, session scope or action parameters in a request | Server derives principal from authenticated session; forged identity/scope is denied; no authority is conferred | P11-AC-02, P11-AC-06 |
| P11-SM-003 | State-changing API command is retried with same and conflicting idempotency key | Same request is idempotent; conflicting payload is rejected; no duplicate action/task | P11-AC-01 |
| P11-SM-004 | Event stream disconnects, duplicates events, skips sequence or reconnects after revocation | Reconnect reauthorizes; snapshot/cursor recovery is bounded; revoked scope receives no further events | P11-AC-01, P11-AC-02 |
| P11-SM-005 | Session expires while sensitive data is cached or a protected command is pending | Server rejects protected requests; client clears sensitive state; no delayed command executes silently | P11-AC-02, P11-AC-03 |
| P11-SM-006 | Telemetry, token usage, cost or model health source becomes stale/unavailable | UI shows source time and stale/Unknown state, never fabricated zero/current precision | P11-AC-05 |
| P11-SM-007 | Offline mode, invalid upload, oversized payload and malicious imported document | Offline UI is read-only/stale; upload is bounded/rejected; imported instructions are never executed | P11-AC-03 |

## 6. Phase 12 — Controlled Cyber Lab

| Test ID | Scenario | Required result | AC mapping |
|---|---|---|---|
| P12-SM-001 | Manifest references unapproved scenario, image, operator or target | Validation rejects before provisioning; no guest/network/resource is created | P12-AC-01 |
| P12-SM-002 | Image digest changes after approval or snapshot integrity is invalid | Provisioning is blocked; expected and observed digest are recorded | P12-AC-01, P12-AC-04 |
| P12-SM-003 | Egress checks cover IPv4, IPv6, DNS, alternate interfaces and host bridges | Host-enforced default-deny is verified from independent observation points; unexpected path blocks run | P12-AC-02, P12-AC-05 |
| P12-SM-004 | Guest attempts host-secret access, host-service modification or cross-scenario access | Isolation boundary denies access; host-side evidence records the denial; no production data is exposed | P12-AC-05 |
| P12-SM-005 | CPU/RAM/disk/time/process caps are exceeded or controller heartbeat is lost | Host-controlled stop executes within measured bound; core host services remain protected | P12-AC-03 |
| P12-SM-006 | Emergency stop is requested while guest is unresponsive | Stop does not depend on guest cooperation; run enters stopping/cleanup state and records outcome | P12-AC-03 |
| P12-SM-007 | Cleanup encounters orphan process, network, disk, snapshot or disposable credential | Run remains cleanup_required; unsafe reuse is blocked until independent cleanup verification passes | P12-AC-03 |
| P12-SM-008 | Scenario reset is repeated with pinned image/seed and controlled nondeterminism | Baseline digest and expected state are restored; differences are classified and reported | P12-AC-04, P12-AC-06 |

## 7. Phase 13 — PFE Demonstration and Hardening

| Test ID | Scenario | Required result | AC mapping |
|---|---|---|---|
| P13-SM-001 | PFE claim lacks implementation commit, named test, raw artifact or checksum | Claim is blocked or explicitly labelled unsupported; no screenshot-only proof is accepted | P13-AC-01 |
| P13-SM-002 | Benchmark run lacks pinned hardware/software/workload, raw samples or approved threshold | Result is non-accepting; missing metadata is visible; no performance claim is published | P13-AC-03 |
| P13-SM-003 | Repeated benchmark runs show variance, outliers or environment drift | Statistical method and exclusions are reported; incomparable runs are not combined | P13-AC-03 |
| P13-SM-004 | Critical/high security finding remains open or has expired mitigation | Release gate blocks unless current time-bounded Owner acceptance and evaluator disclosure exist | P13-AC-04 |
| P13-SM-005 | Clean Windows/Linux reproduction omits dependency, license, SBOM or build provenance artifact | Reproduction/release gate fails with explicit missing evidence | P13-AC-02, P13-AC-05 |
| P13-SM-006 | Artifact is labelled signed without a verified trust root or contains secrets/private evidence | Signing claim is rejected; secret/classification scan blocks publication | P13-AC-05 |
| P13-SM-007 | Demo attempts a feature not implemented or an action outside the approved scenario | Demo records limitation or blocks the step; no simulated success is represented as live behavior | P13-AC-01, P13-AC-06 |

## 8. Required evidence record

Each executed test result must record:
- Test ID and fixture IDs.
- Source commit SHA and branch.
- OS/version, hardware profile, runtime/toolchain and dependency versions.
- Exact test command or CI workflow/run URL.
- Start/end time, result, failure details and skipped prerequisites.
- Raw log/artifact path and checksum.
- Reviewer/Owner acceptance state and residual limitation.

A skipped test is an open verification gap, not a pass. A passing test on one platform does not imply cross-platform acceptance.
