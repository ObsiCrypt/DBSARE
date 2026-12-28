# Phase 4 — Evidence and Environment

**Planning status:** Engineering blueprint — documentation only  
**Authority:** `plan.md`; architecture: `docs/MASTER_ARCHITECTURE.md`  
**Implementation status:** Existing Python foundations are partial. This plan defines the target acceptance scope; it does not claim completion.

## 1. Objective

Establish a trustworthy evidence lifecycle and a queryable, time-aware model of the observed environment. Preserve source meaning and provenance from collection through normalization, correlation, storage, retrieval, export, and investigation use.

## 2. Scope

- Evidence identity, schema versioning, provenance, timestamps, source identity, sensitivity, integrity, and raw-source references.
- Strict validation and deterministic normalization of telemetry and supported imported observations.
- Environment entities and typed relationships with source evidence references.
- Correlation rules that are explainable, deterministic where possible, and confidence-aware.
- Evidence persistence, retrieval, integrity verification, retention, export, and deletion policy.
- Migration and compatibility strategy for existing Python foundations.

Out of scope: model-generated facts without evidence, automatic privilege, graph database selection without benchmarks, and autonomous collection beyond Phase 3 contracts.

## 3. Component design

| Component | Responsibility | Initial owner |
|---|---|---|
| Evidence Contract | Versioned record and validation rules | Shared schema; Python semantics |
| Evidence Ingestion | Accept validated source records and reject malformed input | Python |
| Provenance Manager | Source, collector/parser version, timestamps, transformations, references | Python |
| Integrity Service | Canonicalization, digest creation/verification, export verification | Python initially; Rust only if measured/required |
| Normalization Pipeline | Map validated records into canonical entities/events | Python |
| Environment Registry | Entity identity, attributes, lifecycle and history | Python |
| Relationship Manager | Typed, evidence-backed relationships | Python |
| Correlation Engine | Deterministic rules, candidate links, confidence and explanations | Python |
| Evidence Repository | Transactional persistence and indexed retrieval | Python/storage adapter |

## 4. Data and trust contracts

Every Evidence record must carry a stable ID, schema version, source identity, observation/ingestion timestamps as distinct values, evidence type, payload, provenance, integrity metadata, sensitivity classification, and explicit references to related entities. Missing data remains absent/unknown; it must not be fabricated.

Raw input is immutable after acceptance. Normalized records are derived artifacts linked to their source. Corrections create a new version or superseding record; they do not silently rewrite historical evidence. Correlation creates a candidate relationship with rule/version, supporting evidence IDs, confidence, and rationale.

Imported files and telemetry are untrusted data. Parsing is bounded by file size, record count, nesting, string length, and processing time. No imported text is executable instruction.

## 5. Storage strategy

Keep storage behind repository interfaces. SQLite is the initial baseline where it meets transactional and query requirements. Define separate logical repositories for evidence, environment entities/relationships, and audit. Use migrations, foreign-key integrity, explicit transaction boundaries, indexes for time/source/type/entity queries, and backup/restore verification.

A graph database is not preselected. Benchmark representative traversal, write, retention, backup, and resource workloads before changing storage. Raw large artifacts should use content-addressed external blobs with metadata references rather than unbounded database rows.

## 6. Proposed project structure

```text
dbsare/
  evidence/
    contracts/
    ingestion/
    provenance/
    integrity/
    normalization/
    repository/
  environment/
    entities/
    relationships/
    history/
  correlation/
schemas/
  v1/
  migrations/
tests/
  unit/evidence/
  contract/evidence/
  integration/evidence/
  fixtures/evidence/
```

This is a logical target tree; reconcile names with the actual repository before implementation.

## 7. Dependencies and technology decisions

Prefer Python standard-library facilities for IDs, timestamps, hashing, and SQLite unless a measured requirement justifies a dependency. JSON Schema remains the cross-language validation contract. Evaluate any graph/query library against deterministic behavior, maintenance, license, Windows/Linux support, and memory footprint. Pin dependencies only during implementation after compatibility checks.

## 8. Security and privacy

- Validate schema and size limits before persistence.
- Verify integrity on retrieval/export where required.
- Apply least-privilege access by evidence sensitivity and tenant/workspace scope.
- Redact secrets and minimize personal data at collection and ingestion.
- Preserve tamper-evident audit events for access, export, retention, and deletion.
- Never treat evidence payloads as policy, instructions, or authorization.

## 9. Verification plan

Unit tests: canonicalization, digest stability, schema validation, timestamp handling, normalization determinism, entity identity, relationship constraints, and correlation rule behavior.

Integration tests: ingestion-to-storage-to-retrieval, transaction rollback, duplicate/idempotent ingestion, migration, export/import, backup/restore, corrupted payload rejection, and cross-platform path/encoding behavior.

Property/fuzz tests: malformed JSON, deeply nested objects, huge strings, invalid encodings, duplicate IDs, timestamp extremes, and adversarial parser inputs.

## 10. Exit criteria

- [ ] Versioned Evidence contract and migration policy are documented and validated.
- [ ] Every accepted record has traceable source and provenance.
- [ ] Raw evidence is immutable; derived artifacts retain source links.
- [ ] Integrity verification detects tampering and fails closed where required.
- [ ] Normalization is deterministic and does not invent entities or relationships.
- [ ] Correlation results expose rule/version, evidence, confidence, and explanation.
- [ ] Persistence, retrieval, export, migration, and backup/restore tests pass.
- [ ] Retention, deletion, redaction, and access controls are tested.
- [ ] Windows/Linux CI passes the phase's reproducible acceptance suite.

## 11. Detailed lifecycle specification

The phase-owned lifecycle specification defines ingestion, normalization, entity/relationship resolution, merge/split, correlation, export, retention/deletion, recovery and planned deterministic test IDs P4-SM-001–020. See [Phase 4 Evidence and Environment Lifecycle Specification](../evidence/PHASE_4_EVIDENCE_STATE_TRANSITIONS.md). It is a design artifact only; no schema or runtime implementation is implied.

## 12. Dependencies and handoff

Depends on Phase 1 schemas/configuration and Phase 2 IPC; consumes Phase 3 telemetry contracts. Provides trusted evidence and environment queries to Phases 5, 9, 10, 11, and 12. Phase 4 does not grant action permissions.

## Detailed engineering specification

### 1. Canonical Evidence Record field inventory

The following is a field-level design inventory for a future versioned schema. It is not a claim that these fields are already present in the current schema or database.

| Field | Requirement | Semantics |
|---|---|---|
| `evidence_id` | Required | Stable opaque identifier; never reused. |
| `schema_version` | Required | Contract version, independent of application version. |
| `evidence_type` | Required | Controlled domain type, not arbitrary free-form text. |
| `source_kind` | Required | Collector, imported file, provider, manual Owner input or derived process. |
| `source_id` | Required | Stable source/collector/provider identity. |
| `source_version` | Optional | Collector/parser/provider version or artifact digest. |
| `observed_at` | Optional | Source observation time; may be unknown or uncertain. |
| `ingested_at` | Required | DBSARE ingestion timestamp in UTC. |
| `time_quality` | Required | Known, estimated, missing or invalid; preserve source clock uncertainty. |
| `payload` | Required | Typed payload subject to schema and size limits. |
| `classification` | Required | C0–C3 classification; unknown input defaults to C2 handling. |
| `provenance` | Required | Collection method, source references, transformation chain and software/rule versions. |
| `integrity` | Required | Canonicalization version, digest algorithm identifier and digest value. |
| `related_evidence_ids` | Optional | Explicit causal/derivation links; not a replacement for provenance. |
| `entity_refs` | Optional | Stable environment entity references. |
| `supersedes` | Optional | Earlier evidence revision/record; history remains retained per policy. |
| `idempotency_key` | Optional | Stable source-scoped ingestion key for safe retry. |

Schema rules:
- Distinguish absent, null, empty and unknown; do not collapse them.
- All timestamps use an explicit UTC representation and retain source timezone/offset metadata when relevant.
- Enumerations are versioned; unknown values are rejected or quarantined according to compatibility policy.
- Payload maximums, nesting depth, string lengths and collection sizes must be specified per evidence type.
- Secret-like fields are rejected/redacted before ordinary persistence; never embed credentials in Evidence.

### 2. Evidence integrity and provenance semantics

- Canonicalization must define object-key ordering, number representation, Unicode normalization, encoding and treatment of absent/null fields.
- Digest algorithm and canonicalization version are stored with the digest; algorithm changes require versioned migration/verification support.
- A digest detects modification only relative to a trusted digest; it does not prove source authenticity or prevent an attacker from replacing both payload and digest.
- Source authenticity, collector identity and audit writer identity are separate trust claims.
- Derived evidence records identify input evidence IDs, transformation name/version, parameters that affect output and execution timestamp.
- Export manifests include record IDs, schema versions, digests, classification and export profile; verify before packaging and after import.
- Integrity failure quarantines the record and blocks trusted downstream use until reviewed.

### 3. Environment Entity and Relationship semantics

**Entity**
- Stable entity ID and controlled entity type.
- Canonical key and namespace appropriate to entity type.
- Observed aliases and source-specific identifiers.
- First/last observed timestamps, validity interval and time quality.
- Attribute values with per-attribute evidence references and timestamps.
- Classification, scope, lifecycle state and supersession/merge lineage.

**Relationship**
- Stable relationship ID and controlled predicate.
- Source and target entity IDs with allowed type/cardinality rules.
- Valid-from/valid-to and observed-at timestamps.
- Evidence references and correlation rule/version.
- Confidence semantics and rationale.
- Status: current, historical, disputed or superseded.

Entity resolution:
- Never merge solely on display name.
- Use type-specific stable identifiers and source namespace.
- Weak matches create candidate links requiring corroboration or review.
- Merge must be reversible and preserve original IDs/aliases and evidence lineage.
- Split/reversal creates new revisions; it must not rewrite source evidence.
- Conflicting attributes remain time/source-specific.

### 4. Correlation rule contract

Each rule requires:
- Stable rule ID and version.
- Input evidence/entity types and preconditions.
- Matching keys/window and time semantics.
- Output relationship/assertion type.
- Deterministic ordering and duplicate behavior.
- Confidence type, scoring rationale and calibration status.
- Explanation template and supporting evidence references.
- False-positive/false-negative evaluation dataset.
- Resource/time limits and failure behavior.

A correlation score is not a probability unless calibrated and documented as such. Correlation must not create permission grants or imply malicious intent without supporting evidence.

### 5. Storage and transaction boundaries

- Evidence record plus required provenance/integrity metadata are committed atomically.
- Derived normalization/correlation artifacts commit with their source references or remain explicitly pending; no orphan trusted artifact.
- Idempotent ingestion uses a unique source-scoped key and defines collision behavior.
- Repository interfaces separate evidence, environment projections and audit records even if one SQLite database is initially used.
- Audit durability/append-only semantics are not inferred from ordinary evidence transaction guarantees.
- Migrations are versioned, reversible where feasible and tested against representative prior database snapshots.
- Backup/restore validates record counts, schema versions, foreign-key relationships and integrity digests.
- External blob storage uses content-addressed identifiers, bounded file size and independent digest verification.

### 6. Retention, deletion, redaction and export

- Retention policy is attached to evidence class/type and records its policy version.
- Expiry must account for derived entities, correlation outputs, caches, exports and backups.
- Deletion is a lifecycle state with verifiable completion, not an untracked SQL delete.
- Redaction creates a new export/view representation; it does not mutate the immutable source record.
- Audit-linked evidence retention exceptions require explicit policy and Owner decision.
- Export records requester, scope, time range, redaction profile, manifest digest and approval where required.
- Retention periods remain Owner decisions; no default numeric duration is invented in this plan.

### 7. Phase 4 failure/recovery matrix

| Failure | Required behavior |
|---|---|
| Schema invalid or unsupported | Reject/quarantine; do not normalize or persist as trusted evidence. |
| Duplicate ingestion retry | Return prior result or deterministic duplicate status; do not create duplicate trusted record. |
| Digest mismatch | Quarantine and emit integrity alert/audit evidence. |
| Storage transaction failure | Roll back all coupled writes; retry only with idempotency protection. |
| Normalizer version changes | Create new derived revision and preserve prior transformation lineage. |
| Entity merge conflict | Preserve separate identities/candidate relationship pending review. |
| Export verification failure | Abort export and record failure; never provide a partial trusted package. |
| Backup restore mismatch | Mark restore invalid and block promotion to active store. |

### 8. Phase 4 additional acceptance requirements

- Canonicalization and digest vectors are shared and deterministic across supported runtimes.
- Evidence schema validation covers positive, negative, boundary and unknown-version cases.
- Every derived entity/relationship resolves to its supporting evidence and rule version.
- Entity merge/split is reversible and preserves all original identifiers.
- Storage crash tests prove atomicity for coupled evidence/provenance records.
- Export/import round trips preserve identity, classification, provenance and integrity.
- Deletion/expiry reports include dependent artifacts and unresolved backup/index copies.

### 9. Owner decisions still open

1. Which imported file formats are supported in the first implementation and their strict size/record limits?
2. Which evidence classes require immutable retention for PFE/audit versus configurable expiry?
3. Whether raw payloads live in SQLite blobs or content-addressed external files at each size tier.
4. Which entity types and identity keys are in the initial supported environment model?
5. What exact retention periods and deletion exceptions apply?
6. Which integrity threat level is required: digest-only tamper detection, keyed authentication, or externally anchored tamper evidence?


## 13. Repository-aligned readiness and migration map

The actual source-level gaps, compatibility constraints, P4-SM-001–020 test-to-module mapping, implementation sequence and Owner decision register are maintained in [Phase 4 Repository Alignment and Implementation Readiness](../evidence/PHASE_4_REPOSITORY_ALIGNMENT_AND_READINESS.md).

This companion is the detailed repository-specific readiness authority for Phase 4. Conservative recommendations and closure evidence for the seven Owner decisions are recorded in [Phase 4 Owner Decision Proposal](../evidence/PHASE_4_OWNER_DECISION_PROPOSAL.md). It does not supersede this phase plan, the canonical P4–P7 contracts or the lifecycle specification. The root preparation gate remains controlling; Phase 4 implementation must not begin until that gate is closed.
