# Phase 4 — Evidence and Environment Lifecycle Specification

**Status:** Detailed design draft — documentation only; P4-OD-01–08 Owner-ratified 2026-12-28  
**Authority:** Phase 4 plan, Canonical Contract Specifications P4–P7, State-Machine Register, Data Lifecycle and Classification Matrix  
**Purpose:** Define deterministic lifecycle and recovery semantics for raw evidence, derived evidence, environment projections, correlation results and evidence exports.

## 1. Invariants

1. Raw accepted evidence is immutable. Corrections create a new record/revision and preserve the prior record.
2. Schema validation is not source authentication and does not establish factual truth.
3. No invalid, unsupported-version, oversized, integrity-failing or quarantined evidence enters trusted Brain/Memory/Investigation context.
4. Every derived record preserves direct input evidence IDs, transformation name/version and output-affecting parameter digest.
5. Entity resolution never merges solely on display name. Weak matches remain candidates.
6. Merge/split operations preserve original IDs, aliases, attributes and evidence lineage and are reversible through revisions.
7. Correlation is an analytical relation, not a permission grant or proof of malicious intent.
8. Evidence, Environment and Audit remain separate logical repositories even if an initial deployment uses one physical database.
9. Retention/deletion applies to derived indexes, caches, exports and backup copies according to an explicit policy; no silent partial deletion.
10. The conservative integrity, retention, storage, export and correlation policy baselines are Owner-ratified; numeric retention periods and implementation-specific thresholds remain unselected pending measurement/policy detail.

## 2. Authoritative state owners

| Entity | State owner | Supporting components |
|---|---|---|
| Evidence ingestion request | Evidence Ingestion service | API/IPC adapter, schema validator |
| Raw Evidence record | Evidence Repository | Provenance Manager, Integrity Service |
| Derived Evidence record | Normalization/Derivation service | Integrity Service, Evidence Repository |
| Environment Entity/Relationship projection | Environment Registry | Entity Resolver, Relationship Manager |
| Correlation result | Correlation Engine | Rule Registry, Evidence Repository |
| Evidence export | Export service | Integrity verifier, redaction service, audit writer |
| Retention/deletion job | Retention service | Evidence/Environment repositories, index/cache adapters, audit writer |

## 3. Evidence ingestion lifecycle

### 3.1 States

`received` → `bounded` → `validated` → `integrity_checked` → `persisted`.

Alternative terminal/exception states: `rejected`, `quarantined`, `duplicate`, `conflict`, `failed`.

### 3.2 Transition table

| Transition | Initiator | Preconditions | Atomic effects | Audit/domain event | Failure/recovery |
|---|---|---|---|---|---|
| request → received | Ingestion adapter | Authenticated source/session where applicable; bounded IPC/file envelope | Assign ingestion request ID and correlation | `evidence.ingest_received` | Reject malformed frame before unbounded allocation. |
| received → bounded | Ingestion service | Payload size, nesting, strings, collection counts and parser time within configured limits | Record measured size and parser profile | `evidence.payload_bounded` | Limit violation rejects or quarantines; no normalization. |
| bounded → validated | Contract validator | Supported contract version and evidence-type schema | Validate required fields, enum values, references and classification handling | `evidence.validated` | Unknown major version or invalid fields reject/quarantine. |
| validated → integrity_checked | Integrity service | Canonicalization version supported; source digest or local digest can be checked | Compute/verify digest and bind algorithm/canonicalization metadata | `evidence.integrity_checked` | Mismatch quarantines; digest does not authenticate source identity. |
| integrity_checked → persisted | Evidence Repository | Provenance and integrity metadata complete; idempotency check succeeds; transaction available | Atomically commit raw evidence, provenance and required integrity metadata | `evidence.persisted` | Transaction rollback leaves no trusted partial record. |
| any pre-persist state → rejected | Ingestion/validator | Invalid or prohibited input | Persist bounded rejection reason and source reference where safe | `evidence.rejected` | Rejection record must not retain prohibited secret payload. |
| integrity_checked → duplicate | Evidence Repository | Same source-scoped idempotency key and same canonical content | Return original evidence reference | `evidence.duplicate` | No duplicate trusted evidence record. |
| integrity_checked → conflict | Evidence Repository | Same idempotency key but different canonical content | Reject conflicting write and preserve conflict metadata | `evidence.idempotency_conflict` | Requires source review; never overwrite original. |

### 3.3 Ingestion transaction boundary

Raw Evidence, provenance descriptor, integrity descriptor and source-scoped idempotency mapping are one logical commit. If one required component fails, all coupled writes roll back or remain in an explicitly pending, non-trusted state. Audit persistence is a separate logical concern and must not be assumed to share the evidence transaction.

## 4. Normalization and derived evidence lifecycle

### 4.1 States

`queued` → `transforming` → `validated` → `persisted`.

Alternative states: `rejected`, `failed`, `superseded`, `quarantined`.

### 4.2 Transition table

| Transition | Initiator | Preconditions | Atomic effects | Event | Failure/recovery |
|---|---|---|---|---|---|
| persisted raw → queued | Normalization scheduler | Raw evidence persisted and eligible for this transformation | Create idempotent derivation request with rule/version | `evidence.normalization_queued` | Ineligible evidence remains stored but excluded. |
| queued → transforming | Normalizer | Transformation version available; input refs resolve; resource/time limits admitted | Record worker and transformation execution identity | `evidence.normalization_started` | Worker loss leaves request retryable only under idempotency key. |
| transforming → validated | Normalizer/validator | Output conforms to derived evidence contract; all input refs preserved | Validate output and provenance chain | `evidence.derived_validated` | Invalid output is rejected; raw input remains unchanged. |
| validated → persisted | Evidence Repository | Derived identity and digest computed; input refs exist | Atomically persist derived record and lineage | `evidence.derived_persisted` | Roll back on missing reference or transaction failure. |
| prior derived → superseded | Derivation service | New valid version supersedes prior transformation output | Link old/new revisions; preserve old record | `evidence.derived_superseded` | Never overwrite old derived content. |

A transformation retry with the same input IDs, transformation version and parameter digest must be idempotent. A changed transformation version or output-affecting parameter digest creates a distinct derived revision.

## 5. Environment Entity and Relationship lifecycle

### 5.1 Entity states

`candidate` → `validated` → `active`.

Alternative states: `disputed`, `stale`, `superseded`, `retired`.

### 5.2 Entity transition table

| Transition | Initiator | Preconditions | Atomic effects | Event | Failure/recovery |
|---|---|---|---|---|---|
| observation → candidate | Normalizer/Resolver | Supporting evidence persisted; entity type known | Create candidate identity with source namespace and canonical key | `entity.candidate_created` | Missing source evidence prevents candidate creation. |
| candidate → validated | Entity Resolver | Type-specific identity rule matches; scope compatible; no unresolved hard conflict | Validate identity and attribute provenance | `entity.validated` | Weak match remains candidate; display-name match alone is insufficient. |
| validated → active | Environment Registry | Stable identity and evidence refs valid | Persist active entity revision | `entity.activated` | Duplicate canonical identity is reconciled through deterministic idempotency. |
| active → disputed | Resolver/reviewer | Conflicting evidence or incompatible attributes | Preserve both claims and record conflict refs | `entity.disputed` | No silent overwrite of attributes. |
| active → stale | Lifecycle evaluator | Freshness policy indicates no recent supporting observation | Update projection state only; retain historical evidence | `entity.stale` | Unknown freshness does not imply deleted/absent. |
| active → superseded | Merge/split workflow | Reviewed resolution decision; lineage references available | Create successor revision/entity and preserve prior identity | `entity.superseded` | Reversal creates a new revision; never rewrite source evidence. |
| active/stale → retired | Authorized retention/Owner policy | Explicit retirement condition and audit record | Retain references according to policy; remove from active query projection | `entity.retired` | Retention exception remains explicit. |

### 5.3 Relationship lifecycle

`candidate` → `validated` → `current`.

Alternative states: `disputed`, `historical`, `superseded`, `rejected`.

A relationship may become `current` only when:
- Both endpoint entities exist and belong to an allowed scope.
- Predicate and endpoint types satisfy the predicate catalogue.
- At least one evidence reference supports the relationship.
- Effective and observed time semantics are valid.
- Inferred relationships include rule/version, confidence type and rationale.

Conflicting evidence changes the relationship to `disputed`; it does not delete the earlier assertion. Expiry of a validity interval moves the relationship to `historical`, not to nonexistence.

## 6. Entity merge and split workflow

### 6.1 Merge states

`proposed` → `validated` → `committed`.

Alternative states: `rejected`, `reversed`.

| Transition | Preconditions | Required effects | Recovery |
|---|---|---|---|
| proposed → validated | Type-specific identity evidence and compatible scope; conflicting attributes reviewed | Record candidate survivor, merged IDs, rationale and supporting evidence | Weak/ambiguous match remains proposed. |
| validated → committed | Required review/Owner policy satisfied; all references can be remapped transactionally | Create new entity revision and reversible alias/lineage map | Transaction rollback leaves prior entities intact. |
| committed → reversed | New contradictory evidence or review decision | Create a new revision restoring separate identities and preserving merge history | Never erase prior merge event or evidence lineage. |

Split operations create new entity identities/revisions and explicit partition mappings for attributes/relationships. Historical references remain resolvable through lineage; no evidence record is rewritten.

## 7. Correlation lifecycle

### 7.1 States

`scheduled` → `evaluating` → `validated` → `persisted`.

Alternative states: `skipped`, `failed`, `superseded`, `disputed`.

| Transition | Initiator | Preconditions | Atomic effects | Event | Failure/recovery |
|---|---|---|---|---|---|
| input ready → scheduled | Correlation scheduler | Required evidence/entity inputs exist; rule enabled | Create run ID and deterministic input snapshot | `correlation.scheduled` | Missing inputs yield skipped with reason. |
| scheduled → evaluating | Correlation worker | Rule/version pinned; time/resource budget admitted | Evaluate in deterministic order | `correlation.started` | Timeout produces failed/partial run; no trusted output. |
| evaluating → validated | Correlation validator | Output references resolve; confidence semantics declared; rationale and rule version present | Validate output contract and duplicate behavior | `correlation.validated` | Uncalibrated score cannot be labelled probability. |
| validated → persisted | Correlation Repository | Input snapshot and output digest available | Persist result and lineage | `correlation.persisted` | Idempotent replay returns same result. |
| prior result → superseded | Rule registry/scheduler | Rule or input version changed | Preserve old result and create new result lineage | `correlation.superseded` | No silent rewrite of historical result. |

Correlation results never authorize actions or elevate evidence classification/trust.

## 8. Evidence export lifecycle

### 8.1 States

`requested` → `scope_validated` → `verifying` → `redacted` → `packaged` → `exported`.

Alternative states: `denied`, `failed`, `expired`, `aborted`.

### 8.2 Transition table

| Transition | Initiator | Preconditions | Atomic effects | Event | Failure/recovery |
|---|---|---|---|---|---|
| request → requested | Authenticated Owner/service | Explicit time range, evidence scope and export purpose | Persist export request and correlation ID | `evidence.export_requested` | Unauthenticated requests rejected. |
| requested → scope_validated | Export policy service | Actor access and classification/export policy permit requested records | Freeze selected record IDs and policy revision | `evidence.export_scope_validated` | Deny if scope is ambiguous or broader than grant. |
| scope_validated → verifying | Export service | Every selected record and digest resolves | Verify integrity and provenance | `evidence.export_verification_started` | Any mismatch aborts trusted export. |
| verifying → redacted | Redaction service | Export profile approved for each classification | Produce separate redacted view; preserve source immutability | `evidence.export_redacted` | Redaction failure aborts package. |
| redacted → packaged | Export service | Manifest includes IDs, versions, digests, classification and profile | Create bounded package and manifest digest | `evidence.export_packaged` | Partial trusted package is not released. |
| packaged → exported | Export service | Final digest verified; required audit/approval committed | Make package available within authorized scope | `evidence.exported` | Expiry/revocation before release blocks access. |

## 9. Retention, expiry and deletion lifecycle

### 9.1 States

`eligible` → `reviewed` → `deletion_pending` → `deleted`.

Alternative states: `retained_exception`, `blocked`, `failed`, `verification_pending`.

### 9.2 Transition table

| Transition | Initiator | Preconditions | Atomic effects | Event | Failure/recovery |
|---|---|---|---|---|---|
| eligible → reviewed | Retention service | Retention policy version and dependency graph available | Enumerate raw/derived evidence, entities, indexes, caches, exports and backup copies | `retention.reviewed` | Incomplete dependency graph blocks deletion. |
| reviewed → retained_exception | Policy/Owner | Explicit legal, audit or PFE retention exception | Record scope, reason, Owner authority and review/expiry date | `retention.exception_recorded` | No silent indefinite exception. |
| reviewed → deletion_pending | Retention service | No active hold; all dependencies enumerated; deletion policy permits | Create deletion job and immutable manifest | `retention.deletion_started` | Missing store/index adapter blocks job. |
| deletion_pending → verification_pending | Deletion workers | Primary records and applicable derived artifacts deleted or cryptographically erased | Record per-store completion status | `retention.deletion_applied` | Partial failure remains visible and retryable. |
| verification_pending → deleted | Independent deletion verifier | All required stores, indexes, caches and eligible backup copies verified | Close job with evidence of completion | `retention.deletion_verified` | Any unresolved copy means job remains incomplete/blocked. |
| any eligible/reviewed → blocked | Retention service | Legal hold, audit dependency or unknown copy location | Preserve data and record blocker | `retention.deletion_blocked` | Owner/policy resolution required. |

Retention behavior is constrained by ratified P4-OD-04; numeric durations and class-specific exceptions must be supplied by the versioned retention policy before deletion can be enabled. A deletion request cannot erase immutable audit history required to prove that deletion occurred; the audit policy must define minimal retained metadata.

P4-OD-04 (retention) is Owner-ratified and distinct from P4-OD-05 (storage tiering); numeric durations and measured blob thresholds remain engineering closure items.

## 10. Recovery and consistency rules

- Evidence and provenance writes use one logical transaction.
- Entity/relationship projection updates are replayable from immutable evidence and versioned normalizer/rule definitions.
- Correlation runs pin exact input IDs and rule version; retries cannot silently change inputs.
- Merge/split operations are revisioned and reversible.
- Export packages are immutable after release; re-export with a new redaction profile creates a new package identity.
- Deletion jobs are idempotent and resumable per store; incomplete deletion is never reported as complete.
- Backup restore is not promoted until record counts, schema versions, foreign-key/reference integrity and digest checks pass.
- Audit persistence remains a separate logical repository with its own durable commit and recovery semantics.

## 11. Planned deterministic test catalogue

These IDs define planned tests only; no execution is claimed.

| Test ID | Scenario | Expected result |
|---|---|---|
| P4-SM-001 | Oversized or deeply nested ingestion payload | Rejected/quarantined before unbounded allocation. |
| P4-SM-002 | Unsupported major contract version | Rejected/quarantined; no trusted downstream record. |
| P4-SM-003 | Source digest mismatch | Quarantined; integrity alert/audit record. |
| P4-SM-004 | Same idempotency key and same canonical payload | Original evidence reference returned; no duplicate. |
| P4-SM-005 | Same idempotency key with changed payload | Conflict; original record unchanged. |
| P4-SM-006 | Storage failure during raw evidence/provenance commit | Atomic rollback or explicitly non-trusted pending state. |
| P4-SM-007 | Normalizer retry with same input/version/parameter digest | Same derived result; no duplicate. |
| P4-SM-008 | Normalizer version changes | New derived revision; raw and old derived evidence preserved. |
| P4-SM-009 | Entity match based only on display name | Candidate only; no automatic merge. |
| P4-SM-010 | Entity merge transaction fails | Original entities remain active and unchanged. |
| P4-SM-011 | Entity merge is later contradicted | Reversible split/revision; lineage preserved. |
| P4-SM-012 | Relationship has missing/invalid evidence reference | Rejected; cannot become current. |
| P4-SM-013 | Uncalibrated correlation score labelled probability | Contract validation fails. |
| P4-SM-014 | Correlation input/rule version changes | New run/result; prior result superseded, not overwritten. |
| P4-SM-015 | Export integrity verification fails | Export aborted; no trusted package released. |
| P4-SM-016 | Export includes C2/C3 data outside actor scope | Denied or redacted under explicit approved profile. |
| P4-SM-017 | Deletion dependency graph incomplete | Job blocked; no false deletion completion. |
| P4-SM-018 | One index/cache deletion fails | Job remains incomplete and resumable. |
| P4-SM-019 | Backup restore digest/reference mismatch | Restore rejected; store not promoted. |
| P4-SM-020 | Conflicting observed timestamps and clock uncertainty | Original source time and uncertainty preserved; no fabricated ordering. |

## 12. Owner decisions and blockers

The canonical decision IDs are owned by [Phase 4 Owner Decision Proposal](PHASE_4_OWNER_DECISION_PROPOSAL.md). This lifecycle document must not redefine or reuse those identifiers. The register is:

| Decision ID | Decision | Required before |
|---|---|---|
| P4-OD-01 | Integrity threat level and canonicalization/digest profile | Evidence contract implementation |
| P4-OD-02 | Supported import formats and per-format parser/size/count limits | Import implementation |
| P4-OD-03 | Initial entity types, canonical identity keys and scope boundaries | Environment implementation |
| P4-OD-04 | Retention periods, deletion exceptions and backup deletion policy | Retention implementation |
| P4-OD-05 | Raw payload storage threshold and blob-store policy | Storage implementation |
| P4-OD-06 | Audit store ownership and transaction/durability boundary with Phases 1 and 5 | Trusted evidence export/deletion |
| P4-OD-07 | Export redaction profiles and external disclosure policy | Export acceptance |
| P4-OD-08 | Initial correlation rules, evaluation dataset and confidence calibration policy | Correlation release gate |

No exact retention duration, payload limit or performance threshold is invented here. Values must be selected from Owner policy and measured baseline evidence before implementation.

## 13. Handoff

Phase 4 supplies immutable, provenance-linked evidence and time-aware environment projections to Phases 5, 9, 10, 11 and 12. It consumes Phase 3 telemetry contracts and Phase 1 shared envelope/IPC foundations. Phase 4 does not authenticate actors for privileged actions and does not grant permissions; Phase 5 remains the security authority.
