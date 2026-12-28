# Phase 4 — Repository Alignment and Implementation Readiness

**Review branch:** `phase-4/evidence-environment`  
**Review baseline:** `925ad5360d4680025dbee521abd508c82d7e57d2`  
**Status:** Repository-aligned engineering blueprint — implementation blocked by the root preparation gate  
**Authority:** `plan.md`, `docs/MASTER_ARCHITECTURE.md`, Phase 4 plan, canonical P4–P7 contracts  
**Scope:** Phase 4 only. This document records verified source findings, target ownership, migration constraints, test mapping and unresolved Owner decisions. It does not authorize source changes or claim that Phase 4 is implemented.

## 1. Executive decision

Phase 4 has a useful Python foundation, but the repository does not yet satisfy its exit criteria. The existing code demonstrates basic evidence hashing, in-memory ingestion, SQLite persistence, normalization, an in-memory entity graph and deterministic correlation examples. It does not yet implement the versioned Evidence contract, bounded/quarantined ingestion, immutable raw records, provenance lineage, revisioned environment entities, evidence-backed relationship contracts, durable correlation results, or safe retention/export/restore lifecycle.

**Readiness result: NOT READY FOR IMPLEMENTATION SIGN-OFF.**

Two independent gates apply:

1. **Repository preparation gate:** root `plan.md` permits Markdown documentation only until all Phase 3–13 blueprints pass the shared completeness and consistency review. Phase 4 work must not bypass this gate.
2. **Phase 4 design gate:** the non-Owner technical design is now mapped to the actual repository. The Owner decisions in Section 8 and the cross-phase audit dependencies remain explicit blockers; no retention period, classification exception, integrity threat level, parser limit or legal-retention rule is invented here.

No source code, schema, migration, dependency, Rust crate or runtime behavior is changed by this blueprint.

## 2. Verified current implementation

The following findings were checked against the source files on this branch.

| Area | Verified path | Current behavior | Readiness gap |
|---|---|---|---|
| Evidence record | `dbsare/evidence.py` | Mutable dataclass with source, kind, payload, ID, observed time and SHA-256; payload is deep-copied at construction; canonical JSON sorts keys; integrity is rechecked by access/export methods. | No contract version, source kind/identity separation, ingestion timestamp, classification, provenance object, digest descriptor, quarantine state, immutable revision model or payload bounds. Mutable fields can be changed after construction; verification detects some changes but does not make the object immutable. |
| In-memory ingestion | `dbsare/evidence.py` | `EvidencePipeline` appends records to a process-local list and retrieves by ID/kind. | No durable ingestion state machine, schema-version validation, idempotency key, duplicate/conflict policy, queue bounds, source authentication or quarantine repository. |
| Persistence | `dbsare/storage.py` | SQLite creates `evidence` and `memory` tables; `put_evidence` checks the current object digest; `get_evidence` reconstructs and verifies it. | No migration ledger, provenance/integrity side records, unique source-scoped idempotency mapping, explicit multi-record transaction, immutable insert semantics, environment repository, export manifest, retention job or restore verifier. `INSERT OR REPLACE` can replace a row with the same evidence ID and must not become the final immutable-write policy. |
| Normalization | `dbsare/normalization.py` | Supports `host`, `service`, `port`, `dns_event`, `connection`, `vulnerability` and `alert`; creates basic Brain entities and some host links. | No versioned transformation identity, input-evidence lineage on entities/edges, parameter digest, attribute-level provenance, temporal validity, conflict/dispute handling or derived-record persistence. A service/port relationship is only added when its host is already in the graph. |
| Environment graph | `dbsare/brain.py`, `dbsare/environment.py` | Basic in-memory entity dictionary and relationship tuple list; facade registers hosts, services and ports. | No canonical identity namespace, scope, entity revision, candidate/disputed/stale/retired lifecycle, typed relationship schema, evidence references, merge/split history or persistent query projection. `upsert` replaces the entity value for an existing ID. |
| Correlation | `dbsare/correlation.py` | Produces deterministic in-memory `left_id/relation/right_id/reason` results for a small set of host-reference patterns. | No stable rule ID/version, input snapshot, result identity, confidence type, calibration status, structured rationale, resource limits, durable result, supersession or evaluation dataset contract. |
| Core integration | `dbsare/core.py` | Ingestion writes to the optional SQLite store, normalizes into Brain and records a process-local audit item; correlation projects relationships into Brain. | No single trusted-ingestion transaction spanning evidence, provenance and integrity metadata; no gate preventing every quarantined/unsupported record from downstream use; audit durability is not established. |
| Contract schemas | `schemas/v1/` | Telemetry, Audit, Error, Health and IPC envelope schemas exist. | No `schemas/v1/evidence.schema.json`, Environment Entity/Relationship schema, Provenance schema or Correlation Result schema was found in the reviewed tree. Markdown field inventories are not machine-validated schemas. |
| Phase 4 tests | `tests/test_core_pipeline.py`, `tests/test_correlation.py`, `tests/test_normalization.py` | Basic happy-path pipeline, two correlation patterns, host/service normalization and unsupported-kind no-op are covered. | No dedicated evidence contract, integrity tamper, immutability, idempotency/conflict, transaction-failure, entity revision/merge/split, relationship lineage, retention/export/restore or adversarial-boundary suite was found. |

### 2.1 Existing test baseline

- `tests/test_core_pipeline.py`: ingest → normalize → correlate, investigation evidence lookup, and a basic SQLite persistence round trip.
- `tests/test_correlation.py`: same-host and explicit-host reference examples, including one nested evidence-shaped record.
- `tests/test_normalization.py`: host entity, service-to-existing-host edge, and unsupported evidence no-op.

These are useful regression tests, not proof of Phase 4 acceptance. This document does not claim that tests were executed during this review.

## 3. Target ownership and implementation boundaries

The existing flat modules remain authoritative until a migration is approved and parity tests exist. Do not create duplicate package implementations merely to match the proposed directory tree.

| Capability | Authoritative semantic owner | Existing compatibility surface | Initial implementation language |
|---|---|---|---|
| Evidence contract validation and ingestion lifecycle | Evidence domain | `dbsare/evidence.py`, `dbsare/core.py` | Python |
| Provenance and derivation lineage | Evidence domain | `dbsare/evidence.py`, `dbsare/normalization.py` | Python |
| Digest/canonicalization semantics | Evidence Integrity service | `dbsare/evidence.py` | Python initially; consider Rust only after measured need or security-boundary decision |
| Evidence persistence and migrations | Evidence Repository | `dbsare/storage.py` | Python + SQLite adapter |
| Entity identity and lifecycle | Environment Registry | `dbsare/brain.py`, `dbsare/environment.py` | Python |
| Normalization rules | Normalization service | `dbsare/normalization.py` | Python |
| Correlation rules/results | Correlation Engine | `dbsare/correlation.py` | Python |
| Audit event semantics/durability | Shared Audit domain across Phases 1, 4 and 5 | `dbsare/audit.py`, `schemas/v1/audit-event.schema.json` | Separate logical owner; physical store decision remains open |

**Rust boundary:** Phase 4 does not justify a new Rust crate at this point. Keep evidence semantics and data lifecycle in Python. Rust may later own a measured high-throughput hashing/transform path, or a security-isolated primitive, only after an ADR defines the versioned contract, benchmark evidence, failure semantics and cross-platform parity tests. Do not duplicate business rules in Rust and Python.

**Storage boundary:** SQLite remains the initial candidate behind repository interfaces. Evidence, Environment projections and Audit are separate logical repositories even if a deployment initially uses one database file. A graph database is not selected without representative traversal/write/retention/backup/resource benchmarks.

## 4. Canonical data and lifecycle requirements

The Phase 4–7 contract draft and lifecycle specification remain normative design inputs. The following implementation rules are mandatory:

1. Raw accepted evidence is immutable. Corrections and reprocessing create new records/revisions; no in-place rewrite.
2. Source observation time and DBSARE ingestion time remain distinct. Unknown or uncertain source time is preserved as unknown/uncertain.
3. Schema conformance, digest validity, source authenticity and factual truth are separate claims.
4. Every accepted record has source identity, provenance, classification, a versioned payload contract and a digest descriptor.
5. Every derived record carries all direct input evidence IDs, transformation ID/version, output-affecting parameter digest and execution time.
6. Every Environment attribute and relationship resolves to supporting evidence. Unresolved references remain explicit; they are never silently dropped or fabricated.
7. Entity resolution uses type-specific keys and source namespace. Display-name-only matches remain candidates.
15. Phase 3 Telemetry Event v1 has no persistent host ID and no IP/MAC or endpoint-address fields; Phase 4 cannot claim durable cross-session host identity or derive NetworkEndpoint entities from those events.
8. Entity merge/split is revisioned, reversible and lineage-preserving. Conflicts are represented as disputed claims, not overwrites.
9. Correlation outputs pin the exact input snapshot and rule version. Confidence declares its semantics; an uncalibrated score is never labelled a probability.
10. Correlation is not authorization and does not independently establish malicious intent.
11. Evidence, Environment and Audit have distinct logical ownership and retention semantics.
12. Export is a new redacted, manifest-bound artifact. It never mutates the raw record.
13. Retention/deletion is a resumable lifecycle over primary records, derived records, indexes, caches, exports and backup copies. Partial deletion is never reported as complete.
14. Untrusted imported text is data, not instructions. Parsing must be bounded before expensive allocation or downstream processing.

## 5. Phase 4 test and evidence plan

The lifecycle catalogue `P4-SM-001`–`P4-SM-020` remains the detailed scenario source. The following maps those cases to repository surfaces and acceptance evidence. Proposed test paths are targets, not files that currently exist.

| Test IDs | Target test area | Main invariant under test | Required artifact |
|---|---|---|---|
| P4-SM-001–003 | `tests/unit/evidence/test_ingestion_bounds.py`, `test_contract_validation.py`, `test_integrity.py` | Reject/quarantine oversized, unsupported or digest-failing input before trusted persistence. | Positive/negative schema fixtures, bounded-parser report, tamper report. |
| P4-SM-004–006 | `tests/integration/evidence/test_ingestion_idempotency.py`, `test_ingestion_transactions.py` | Same key/content is idempotent; same key/different content conflicts; coupled writes roll back. | Duplicate/conflict fixtures and injected storage-failure report. |
| P4-SM-007–008 | `tests/unit/evidence/test_derivation_lineage.py` | Same inputs/version/parameter digest replay deterministically; changed transform creates a new revision. | Derived-record lineage comparison. |
| P4-SM-009–011 | `tests/unit/environment/test_entity_resolution.py`, `test_entity_revisions.py` | Display name alone cannot merge; failed merge preserves originals; reversal preserves lineage. | Entity identity and merge/split revision report. |
| P4-SM-012 | `tests/unit/environment/test_relationship_contract.py` | Missing/invalid evidence references cannot produce a current relationship. | Relationship validation fixture set. |
| P4-SM-013–014 | `tests/unit/correlation/test_rule_contract.py`, `test_correlation_replay.py` | Confidence semantics are explicit; changed inputs/rule version create a new result. | Rule-version/input-snapshot report. |
| P4-SM-015–016 | `tests/integration/evidence/test_export_integrity.py`, `test_export_scope_redaction.py` | Integrity failure aborts export; out-of-scope sensitive records are denied or redacted only under an approved profile. | Export manifest, redaction and denial report. |
| P4-SM-017–018 | `tests/integration/evidence/test_retention_dependencies.py`, `test_retention_resume.py` | Incomplete dependency graph blocks deletion; failed store/index deletion remains incomplete and resumable. | Per-store deletion manifest and verification report. |
| P4-SM-019 | `tests/integration/evidence/test_backup_restore.py` | Digest/reference/schema mismatch prevents restore promotion. | Restore verification report. |
| P4-SM-020 | `tests/unit/evidence/test_time_quality.py` | Conflicting source times and clock uncertainty are preserved without fabricated ordering. | Time-quality fixture report. |

### 5.1 Producer-to-entity compatibility boundary

The current Telemetry Event v1 contract emits `host.snapshot`, `process.snapshot`, `network_interface.snapshot` and `service.snapshot`. It does not emit a persistent host identifier, IP/MAC addresses or NetworkEndpoint records. Consequently:

- Host observations from this producer remain scoped to the collection/source context unless a separately approved identity source is introduced.
- Process identity requires a host-observation scope and PID plus a valid start time; missing identity inputs leave an unresolved observation, not a fabricated stable entity.
- Service identity uses host-observation scope, service manager and service name; display name alone is insufficient.
- NetworkEndpoint is part of the proposed initial entity catalogue only for another explicitly supported source contract that permits endpoint address data; it is not populated from Phase 3 network-interface counters.

This compatibility boundary must be represented in positive/negative fixtures and reviewed with P4-OD-03 before schema freeze.

### 5.1 Required fixture families

Create versioned fixtures only during the implementation stage, after the contract decisions are accepted:

- Valid minimal record for each initially supported evidence type.
- Missing required field, wrong primitive type, unknown enum, unsupported major contract version.
- Null vs absent vs empty values; Unicode normalization; integer/float edge cases; invalid/non-finite numbers.
- Maximum accepted payload and one-over-limit payload for every configured bound.
- Deep nesting, excessive collection count, oversized strings, malformed encoding and parser timeout.
- Digest golden vectors for canonical object-key order, Unicode, numeric representation and absent/null semantics.
- Same idempotency key + same canonical content; same key + different content; different source namespace.
- Valid, unresolved, stale, disputed and superseded entity/relationship references.
- Merge/split conflict, replay and rollback.
- Correlation with duplicate inputs, changed rule version, changed input snapshot, contradictory evidence and uncalibrated confidence.
- Export with approved redaction, denied scope, digest mismatch and expired/revoked access.
- Retention with legal/Owner hold, missing dependency, partial store failure, backup copy and successful independent verification.

### 5.2 Platform and failure matrix

Phase 4 semantics should be platform-neutral. The same Python contract/integration suite must run on supported Windows and Linux CI. Platform-specific tests are required only where filesystem behavior, SQLite locking/atomicity, path/encoding or backup operations differ.

Required injected failures include: process interruption before/after each transaction boundary; disk full/read-only store; SQLite busy/locked; malformed/corrupt database; missing blob; digest mismatch; worker timeout/cancellation; duplicate replay; interrupted export; and deletion failure in one dependent store.

No acceptance result is recorded until the workflow evidence identifies commit, OS, Python version, command, result and retained artifact.

## 6. Implementation sequence after the global gate closes

This is the recommended Phase 4 execution order. It preserves the existing foundation and minimizes cross-domain coupling.

1. **P4-A — Contract freeze:** approve Evidence v1, Provenance v1, Environment Entity/Relationship v1 and Correlation Result v1 field semantics; add machine-readable JSON Schemas and golden fixtures; define compatibility rules.
2. **P4-B — Evidence trust boundary:** implement bounded validation, canonicalization/digest descriptor, immutable raw records, source-scoped idempotency, conflict handling and quarantine. Do not allow untrusted records into Brain/Memory/Investigation.
3. **P4-C — Persistence correctness:** add versioned SQLite migrations and repository interfaces; commit raw evidence + provenance + integrity metadata atomically; replace overwrite semantics with immutable insert/conflict behavior; add backup/restore verification.
4. **P4-D — Deterministic derivation:** version normalizers, persist derived records and direct input lineage, use parameter digests, preserve old outputs and make retries idempotent.
5. **P4-E — Environment Registry:** add typed canonical identity, namespaces/scopes, attribute-level evidence, temporal validity, revisions and explicit candidate/disputed/stale/superseded/retired states.
6. **P4-F — Relationship and resolution workflows:** validate endpoint types/cardinality and evidence references; implement reversible merge/split with history and rollback.
7. **P4-G — Correlation:** define rule registry and deterministic execution; persist exact input snapshot, rule/version, output, confidence type, rationale and result lineage.
8. **P4-H — Export and lifecycle:** add scope validation, redaction profiles, signed/hashed manifests as decided by ADR, retention dependency graph, resumable deletion and independent verification.
9. **P4-I — Cross-phase integration:** verify trusted evidence handoff to Brain/Memory/Investigation, Audit ownership with Phase 1/5, and no permission elevation through correlation.
10. **P4-J — Acceptance:** run the full deterministic, failure-injection, Windows/Linux and regression matrix; record artifacts; request Owner acceptance only after all required evidence is present.

Do not reorder steps in a way that allows Environment or Correlation to consume unvalidated raw inputs.

## 7. Migration and compatibility constraints

- Preserve `dbsare.evidence.Evidence`, `EvidencePipeline`, `dbsare.storage.SQLiteStore`, `dbsare.normalization.normalize`, `dbsare.brain.Brain`, `dbsare.environment.EnvironmentModel` and `dbsare.correlation.CorrelationEngine` as compatibility surfaces during migration.
- Add contract adapters/facades before changing existing call signatures.
- Never reinterpret legacy evidence as fully trusted merely because it can be deserialized. Legacy records without provenance/classification/digest-version metadata require an explicit migration state and must not bypass validation.
- Do not use `INSERT OR REPLACE` for immutable raw evidence. A duplicate identity must be classified as exact duplicate, conflict or migration error.
- A migration must be tested against a copy of representative prior databases; preserve backup and rollback path.
- Do not silently rebuild the Brain graph from incomplete evidence. Rebuilds must be deterministic, versioned and compare expected record/edge counts and lineage.
- Do not move flat modules into proposed subpackages until parity, import compatibility and migration tests pass.

## 8. Owner-ratified decisions and remaining technical closure

All eight recommendations P4-OD-01–08 were explicitly approved by the Owner on **2026-12-28** and are recorded as binding baselines in [Phase 4 Owner Decision Proposal](PHASE_4_OWNER_DECISION_PROPOSAL.md). The decisions are no longer awaiting Owner ratification. Their technical closure evidence remains outstanding where specified; approval does not invent numeric limits, retention periods or a physical Audit-store topology.

The following Owner-ratified decisions constrain implementation. Their technical evidence and measurements remain required:

| Decision ID | Ratified Owner decision | Accepted baseline | Remaining technical closure |
|---|---|---|---|
| P4-OD-01 | Integrity threat level and canonicalization/digest profile | Versioned canonical JSON profile with SHA-256 for accidental/tamper detection; add keyed or externally anchored authenticity only if the threat model requires it. | Contract freeze, digest vectors, integrity implementation |
| P4-OD-02 | Initial supported import formats and exact parser/payload limits | Start with Phase 3 Telemetry Event v1 plus bounded JSON import; define per-type byte/depth/string/collection/time limits from resource tests. | Ingestion bounds and fixtures |
| P4-OD-03 | Initial entity types, canonical keys and scope boundaries | Start with Host, Process, Service and NetworkEndpoint; reconcile identity keys with Phase 3 fields and preserve scope boundaries. | Environment schema and resolution |
| P4-OD-04 | Retention durations, immutable PFE/audit exceptions and legal holds | No numeric defaults; require explicit policy version, Owner, rationale and review/expiry for every exception. | Retention/deletion |
| P4-OD-05 | Raw large-artifact storage threshold and blob-store policy | SQLite metadata + content-addressed external blobs only when measured size/backup behavior justifies it. | Repository schema and backup/restore |
| P4-OD-06 | Audit physical store, append-only/integrity guarantee and failure policy with Phases 1/5 | Keep Audit logically separate; select one durable writer and define fail-closed/fail-visible behavior for audit outage. | Trusted ingestion/export/retention acceptance |
| P4-OD-07 | Export redaction profiles and external disclosure policy | Local-only default; explicit scope and classification review; never lower classification by inference. | Export acceptance |
| P4-OD-08 | Initial correlation rules, evaluation dataset and confidence calibration policy | Start with a small deterministic catalogue; scores remain heuristic unless calibrated on a versioned dataset. | Correlation release gate |

The Owner has ratified all eight recommendations. The accepted policy baselines are binding; implementation remains gated on the technical ADRs, measurements, canonical schemas, fixtures and acceptance evidence listed above.

## 9. Phase 4 exit checklist

| Requirement | Design artifact | Implementation evidence required | Current assessment |
|---|---|---|---|
| Versioned Evidence/Provenance contracts | P4–P7 canonical contract draft | Canonical schemas, compatibility tests, positive/negative/boundary fixtures | Not met |
| Immutable raw evidence and derived lineage | Lifecycle specification | Mutation, supersession, replay and lineage tests | Not met |
| Integrity and bounded ingestion | Lifecycle specification + this readiness map | Golden digest vectors, parser-boundary tests, quarantine integration | Not met |
| Deterministic normalization | Phase 4 plan | Versioned transform records and replay tests | Partial foundation only |
| Environment entities/relationships | Canonical contract draft | Scope, identity, evidence-backed attributes/edges, revisions and merge/split tests | Not met |
| Correlation | Canonical contract draft | Rule registry, confidence semantics, pinned inputs, durable results and replay tests | Partial foundation only |
| Persistence/migrations/backup/restore | Phase 4 plan | Migration, crash, backup, restore and integrity reports | Not met |
| Export/redaction/retention/deletion | Lifecycle specification | Scope, redaction, dependency and independent deletion verification | Not met |
| Cross-phase trust/Audit handoff | Contract register + Phase 1/5 plans | Integration tests and durable Audit evidence | Not met |
| Windows/Linux acceptance | Acceptance traceability matrix | Successful matrix runs with retained evidence | Not met |

**Phase 4 must remain “Partial Python foundation” until implementation and reproducible acceptance evidence satisfy the root plan's exit criteria.** Documentation completion is not Phase completion.

## 10. References

- [Phase 4 plan](../roadmap/PHASE_4_EVIDENCE_AND_ENVIRONMENT.md)
- [Evidence and Environment lifecycle specification](PHASE_4_EVIDENCE_STATE_TRANSITIONS.md)
- [Canonical Contract Specifications P4–P7](../architecture/CANONICAL_CONTRACT_SPECIFICATIONS_P4_P7.md)
- [Contract Register](../architecture/CONTRACT_REGISTER.md)
- [Repository-Aligned Target Tree](../architecture/REPOSITORY_TARGET_TREE.md)
- [Data Lifecycle and Classification](../architecture/DATA_LIFECYCLE_AND_CLASSIFICATION.md)
- [State-Machine Register](../architecture/STATE_MACHINE_REGISTER.md)
- [Acceptance Traceability Matrix](../testing/ACCEPTANCE_TRACEABILITY_MATRIX.md)
- [Master Phase Status](../roadmap/PHASE_STATUS.md)
- Root [`plan.md`](../../plan.md)
