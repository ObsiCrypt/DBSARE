# Phase 4 — Owner Decision Proposal

**Status:** Owner-ratified decision baseline — 2026-12-28  
**Authority:** Root `plan.md`, Phase 4 plan, canonical P4–P7 contract draft, lifecycle specification  
**Purpose:** Record the Owner-ratified Phase 4 decisions P4-OD-01–08, their conservative policy baselines, consequences and remaining technical closure evidence. Ratification does not invent unmeasured resource limits, retention durations or cross-phase implementation details.

## Decision summary

| ID | Recommended baseline | Can be frozen from current evidence? | Remaining closure condition |
|---|---|---|---|
| P4-OD-01 | Versioned deterministic canonical JSON + SHA-256 for integrity checking; explicitly not source authentication | Yes, as a technical baseline | Golden vectors and ADR review must validate canonicalization details |
| P4-OD-02 | Initially accept Phase 3 Telemetry Event v1 and bounded JSON imports only; reject unsupported formats | Partially | Exact byte/depth/record/time limits require benchmark-backed values |
| P4-OD-03 | Start with Host, Process, Service and NetworkEndpoint entity types; treat Port as a typed endpoint attribute or relation endpoint only if the canonical model requires it; keep Vulnerability/Alert/DNS/Connection as evidence or finding records, not entities by default | Yes, subject to Phase 3 producer contract reconciliation | Confirm identity keys and scope rules against actual Phase 3 event fields |
| P4-OD-04 | No automatic expiry/deletion until a versioned Owner retention policy exists; legal/Owner holds block deletion; preserve audit/PFE evidence under explicit policy | Policy behavior can be frozen; durations cannot | Owner must define durations, review/expiry and any immutable retention classes |
| P4-OD-05 | SQLite stores bounded metadata and ordinary evidence; large payloads use content-addressed external blobs only after a measured threshold is approved | Architecture can be frozen; threshold cannot | Benchmark database/blob performance, backup and restore on Windows/Linux |
| P4-OD-06 | Keep Audit logically separate from Evidence; do not let Evidence become the audit system of record | Yes, logical ownership only | Cross-phase ADR must select physical writer/store, durability and outage policy across Phases 1, 4 and 5 |
| P4-OD-07 | Local-only export by default; require explicit scope; preserve source classification; redact or deny C2/C3 fields under an approved profile; no external transfer by inference | Yes, conservative default | Owner must approve named redaction profiles and external disclosure rules |
| P4-OD-08 | Start with an explicitly approved, deterministic correlation-rule catalogue; pin input snapshot and rule version; expose heuristic confidence as non-probabilistic unless calibrated | Partially | Owner must approve initial rules, evaluation dataset and confidence calibration policy |

## P4-OD-01 — Integrity and canonicalization

**Recommendation:** Adopt a versioned canonical JSON profile and SHA-256 digest descriptor for deterministic integrity checking. The descriptor must identify both algorithm and canonicalization profile version. Golden vectors must cover object-key ordering, UTF-8, Unicode normalization policy, number representation, absent/null/empty distinctions and rejected non-finite numbers.

**Security boundary:** SHA-256 detects changes only when the expected digest is itself trusted. It does not authenticate the source, prevent replacement of both payload and digest, or provide append-only audit guarantees. Do not describe this baseline as a signature, MAC, trusted timestamp or externally anchored tamper-evidence system.

**Closure evidence:** Canonicalization ADR, cross-platform golden vectors, mutation tests and an explicit statement of the threat model.

## P4-OD-02 — Initial import formats and limits

**Recommendation:** Support only:
1. Phase 3 Telemetry Event v1 from the trusted internal contract path.
2. Bounded JSON import through a dedicated untrusted-input parser.

Reject archives, arbitrary binary formats, executable formats and implicit format sniffing in the first implementation. Additional formats require a parser-specific threat review and versioned contract.

**Limits:** Do not hard-code arbitrary limits in this decision proposal. Before implementation, record numeric maximums for total bytes, records, nesting depth, string length, collection length, parse duration and concurrent imports. Derive them from the accepted Phase 3 event bounds, the Owner-approved resource envelope and repeatable Windows/Linux measurements. Every limit needs an at-limit and one-over-limit fixture.

## P4-OD-03 — Initial Environment entity catalogue

**Recommendation:** Begin with Host, Process, Service and NetworkEndpoint. Preserve Port as a typed value/endpoint attribute unless the canonical relationship model demonstrates a need for a separately addressable Port entity. DNS observations, connections, alerts and vulnerability findings remain evidence/finding records initially; they may reference the above entities but must not become entities merely because they have a display label.

**Identity constraints:**
- Host identity is scoped and based on stable host identifiers with source namespace; hostname alone is a candidate, not a merge key.
- Process identity is host-scoped and time-bounded; PID alone is never globally stable.
- Service identity is host-scoped and uses the strongest available service manager/service identity; display name alone is insufficient.
- NetworkEndpoint identity is typed and normalized by address family/address plus applicable transport/port and scope; time and observation source remain attached.
- Cross-scope merge is denied unless a future explicit policy permits it.

**Producer boundary:** Telemetry Event v1 has no persistent host ID and does not emit IP/MAC addresses or network endpoint records. Host identity therefore cannot be treated as durable across collection sessions from this source alone. NetworkEndpoint entities require a separate supported source contract that explicitly permits endpoint address data. Do not synthesize identity from hostname, hardware fingerprints or display names.

**Closure evidence:** Field-to-key mapping against Phase 3 Telemetry Event v1, negative identity fixtures, and explicit scope semantics.

## P4-OD-04 — Retention, immutable records and legal holds

**Recommendation:** Fail safe: automatic expiry/deletion remains disabled until a versioned Owner retention policy is configured. A legal hold or explicit Owner hold blocks deletion and must be auditable. Retention evaluation must include derived records, indexes, caches, exports and backup copies.

Do not invent numeric retention periods in the engineering plan. The Owner policy must define duration by class/type, start event, review/expiry, exception authority and backup-copy treatment. Any PFE/audit preservation exception must identify its owner, rationale and review date. Deletion completion must not be reported while any required dependent copy remains unverified.

## P4-OD-05 — Large artifact storage

**Recommendation:** Keep SQLite as the initial repository for bounded metadata and ordinary payloads. Introduce content-addressed external blobs for large artifacts only after measurement shows that inline storage harms transaction latency, database growth, backup/restore or memory bounds.

Do not select a universal byte threshold before benchmarking. The ADR must compare at least representative small/medium/large artifacts, transaction cost, deduplication, filesystem permissions, atomic promotion, crash recovery, backup/restore, deletion and digest verification on Windows and Linux.

## P4-OD-06 — Audit ownership and outage behavior

**Recommendation:** Evidence, Environment and Audit remain distinct logical domains. Evidence may reference Audit events but must not own or replace the authoritative Audit ledger.

The cross-phase ADR must define:
- One authoritative durable writer/ledger contract for each event class.
- Rust broker ownership of security-critical execution/approval events, with Core/Agent/provider writers using the same authenticated event contract.
- Append-only and integrity guarantees, actor authentication, event ordering and correlation.
- Whether a protected operation fails closed when its required audit commit is unavailable.
- Recovery, replay, retention, export and backup verification.

**Open:** The physical database/file/service and exact cross-process writer topology remain unselected until Phases 1, 4 and 5 are reconciled.

## P4-OD-07 — Export and disclosure

**Recommendation:** Default to local-only export. Every export must declare requester, purpose, scope, time range, classification handling, redaction profile, manifest digest and creation time. Preserve original classification; redaction creates a new derived export and never mutates raw evidence.

C2/C3 content must be denied or redacted unless a named, Owner-approved profile explicitly permits the fields and destination. External transfer requires an explicit Owner decision and policy check; a model or Agent cannot lower classification or authorize disclosure.

**Closure evidence:** Named profile catalogue, field-level tests, denied-scope fixtures, export manifest verification and external-transfer negative tests.

## P4-OD-08 — Initial correlation rules and confidence

**Recommendation:** Do not enable open-ended or model-invented correlation rules in the first implementation. Begin with a small, versioned catalogue of deterministic rules whose input types, preconditions, matching keys, time windows, tie-break order, output relation, resource limits and failure behavior are explicit. Every result pins the exact input evidence/entity snapshot and rule version, and preserves supporting and contradicting evidence.

Confidence must declare its semantics (`heuristic`, `ordinal`, `calibrated_probability`, or `unknown`). A numeric score is not a probability unless calibration has been demonstrated on a versioned evaluation dataset. Correlation cannot establish malicious intent by itself, merge entities automatically, elevate trust/classification or authorize actions.

**Closure evidence:** Owner-approved initial rule catalogue, versioned positive/negative evaluation dataset, deterministic replay fixtures, false-positive/false-negative reporting and a documented calibration status.

## Owner ratification record

**Ratification:** The Owner explicitly approved all eight recommendations (P4-OD-01 through P4-OD-08) as written on **2026-12-28**. No amendments were requested. These recommendations are now the authoritative Phase 4 Owner decision baseline.

**Interpretation:** Accepted policy and architecture baselines are binding for subsequent Phase 4 design. The closure evidence listed under each decision remains required before the corresponding implementation contract or acceptance gate can be considered complete. Numeric parser limits, retention durations, blob-storage threshold, and the physical Audit writer/store topology remain measurement- or cross-phase-dependent engineering deliverables; this approval does not fabricate those values or select an unreviewed physical topology.

## Required disposition format

For each P4-OD item, the final decision record must state one of:
- **Accepted:** Owner approves the recommendation as written.
- **Accepted with changes:** Owner records the exact amended rule.
- **Deferred:** the item remains a named implementation blocker with an owner and trigger.
- **Rejected:** record the replacement decision and rationale.

The Owner ratification above accepts the stated conservative recommendations. It does not convert an unmeasured numeric threshold or a cross-phase physical storage choice into a verified technical fact.

## Phase 4 gate impact

The eight Owner decisions are ratified. This record does not itself close Phase 4 technical design or the root Phases 3–13 preparation gate. Implementation remains prohibited until the root gate is explicitly closed. Phase 4 implementation must still produce the schemas, fixtures, migration, tests and reproducible Windows/Linux acceptance evidence listed in the repository-alignment/readiness document.
