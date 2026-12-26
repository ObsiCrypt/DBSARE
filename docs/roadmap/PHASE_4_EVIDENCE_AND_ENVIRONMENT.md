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

## 11. Dependencies and handoff

Depends on Phase 1 schemas/configuration and Phase 2 IPC; consumes Phase 3 telemetry contracts. Provides trusted evidence and environment queries to Phases 5, 9, 10, 11, and 12. Phase 4 does not grant action permissions.
