# Cross-Phase Data Lifecycle and Classification Matrix — Phases 3–13

**Status:** Owner-ratified conservative policy baseline — 2026-12-28; technical retention values, platform ADRs and verification evidence remain  
**Scope:** Data handled by DBSARE across collection, processing, storage, use, export, retention and deletion.  
**Rule:** This matrix is a design specification. It does not claim that all controls are implemented.

## 1. Classification model

Use the least permissive classification that accurately describes the content. Classification attaches to records and derived artifacts, not merely to a database/table.

| Class | Meaning | Default handling |
|---|---|---|
| C0 — Public | Public documentation, published threat intelligence and intentionally public release artifacts | May be shared subject to license, integrity and attribution. |
| C1 — Internal | DBSARE configuration, non-sensitive operational metadata, generic diagnostics | Local access limited to authorized Owner/Agents/services; no automatic external provider transfer. |
| C2 — Sensitive | Host/process/network telemetry, asset identifiers, investigation details, security posture, private prompts and Agent context | Local-first, least privilege, purpose limitation, explicit export/provider policy and redaction. |
| C3 — Secret | API keys, tokens, credentials, private signing material, recovery secrets | Dedicated secret storage; never ordinary logs, prompts, audit payloads, UI reads or evidence exports. |

Classification must be explicit for imported data. Unknown classification defaults to C2 for handling and is not eligible for external provider transfer until reviewed. Secret-like fields are rejected or separately vaulted, not merely labelled C3 inside ordinary evidence.

## 2. Data-domain lifecycle matrix

| Data domain | Source/producer | Processing and authoritative owner | Storage/retention design | Access/export/deletion constraints |
|---|---|---|---|---|
| Raw telemetry | Rust collectors (Phase 3) | Schema validation and provenance in Python ingestion; raw payload remains immutable | Evidence store; retention policy by event class and operational purpose | C2 default; Agent scope and Owner policy; export redacts host/user identifiers unless explicitly approved; expiry cascades to derived references where legally/operationally allowed. |
| Normalized observations | Phase 4 normalizer | Deterministic normalization with rule/version identity | Store as derived evidence linked to raw record | C2; never presented as raw fact; re-normalization creates a new revision, not overwrite. |
| Environment entities/relationships | Phase 4 normalization/correlation | Environment domain owns entity identity and temporal relation semantics | Versioned graph/relational representation with evidence links | C2; merge/split retains lineage; deletion must handle edges and cached projections. |
| Audit events | Core, policy, Rust broker, Agent/model/workforce/lab services | Audit domain owns event semantics; logically separate from Evidence; physical writer/store ADR spans Phases 1, 4 and 5 | Append-oriented durable store with integrity verification, retention and backup plan | C1/C2 depending payload; no secrets; authenticated actor binding; protected actions fail closed if required audit durability is unavailable; export redacted and access-audited. |
| Policy/approval records | Policy service, Owner approval workflow, Rust broker | Phase 5 security authority | Durable decision/receipt/result records linked to audit | C2; approval receipts must be exact-action-bound; secrets/private key material never stored in receipts; revocation and expiry enforced. |
| Provider/model configuration | Owner and Phase 6 registry | Model registry owns non-secret metadata; secret manager owns credentials | Versioned configuration; secret references stored separately from secret values | C1 for safe metadata, C3 for credentials; UI shows presence/status, not values; provider export only through explicit policy. |
| Inference prompts/responses | Agents/Core and model adapters | Phase 6 adapter normalizes request/response; Phase 7 owns Agent context scope | Transient by default; persistence only when required for task/audit/evidence and governed by retention | C2 by default; C3 content blocked/redacted; external provider transfer requires classification, allowlist and Owner-approved policy; usage metadata retained separately from prompt content. |
| Usage/cost records | Provider usage response, local runtime counters, scheduler | Phase 8 ledger preserves source/provenance | Append-oriented usage ledger; reconcile estimates with provider-reported/invoice-confirmed values | C1/C2; never invent missing cost; distinguish reported, estimated, invoice-confirmed and unknown; export aggregated by default. |
| Agent/task/message context | Owner, CEO and employee Agents | Phase 7 organization/task runtime | Task records durable as needed; conversation retention configurable by scope and privacy policy | C2; direct Owner-to-Agent conversations are not automatically visible to CEO/other Agents; delegation shares only explicitly granted context. |
| Memory/knowledge/hypotheses | Evidence, verified outcomes, Owner input and reasoning | Phase 9 Memory/Brain/Reasoning services | Separate stores/indexes by scope and class; provenance and expiry required | C2; cross-Agent access requires explicit grant; model-generated claims remain hypotheses until validated; deletion includes derived indexes/caches subject to documented retention exceptions. |
| Investigation cases/reports | Phase 10 workflows and evidence | Investigation service owns case revisions and report provenance | Durable case/timeline/report snapshots | C2; external intelligence is attributed; report export redacts sensitive details and includes evidence snapshot/version. |
| Dashboard/API/session data | Core services and UI clients | Core API owns authorization; client cache is non-authoritative | Session/token metadata and bounded read caches | Session credentials C3; caches C2; no secrets in browser/local logs; session revocation invalidates server-side access. |
| Lab scenarios and results | Owner-authored manifests, synthetic systems and lab collectors | Phase 12 lab controller and evaluator | Versioned manifests, image digests, run logs, snapshots and ground truth | C1/C2; lab data must be clearly labelled; no production/third-party target data by default; cleanup and snapshot retention bounded. |
| PFE/benchmark/release artifacts | CI, tests, evaluators and release process | Phase 13 evidence/evaluation owner | Immutable versioned reports, benchmark raw data, SBOM, checksums and release provenance | C0 only after review/redaction; internal raw logs may remain C1/C2; no secrets or private telemetry in public artifacts. |

## 3. Processing rules

### 3.1 Collection and ingestion

- Collect only fields justified by an approved defensive use case.
- Preserve source identity, collection capability, timestamp, truncation, timeout and permission-denial metadata.
- Bound payload size, nesting, string length, collection count and processing time.
- Treat malformed or unknown-version input as untrusted; quarantine or reject without partial trusted ingestion.
- Do not interpret absence of data as proof that an asset, process, service or event does not exist.

### 3.2 Derivation and correlation

- Every derived object records input evidence references, transformation/rule version and creation time.
- Derived data never silently replaces source evidence.
- Confidence, source reliability and model-generated certainty remain separate fields/concepts.
- Conflicting observations are retained with temporal/source context rather than flattened into one asserted fact.
- Deletion/expiry of source data must trigger a defined review of dependent derived artifacts.

### 3.3 Model/provider boundary

- Classify data before prompt construction, retrieval augmentation or tool-result inclusion.
- Apply provider allowlists, region/endpoint constraints, retention terms and Owner policy before external transmission.
- Secrets are excluded from prompts, traces and ordinary model context.
- Record the provider/model/endpoint and policy decision used for each external request without copying secret credentials.
- Provider-reported usage and local estimates remain separately attributable.

### 3.4 Export and disclosure

- Export packages declare schema versions, classification, time range, source provenance and redaction profile.
- Verify integrity before export and include checksums/manifests.
- Preview sensitive fields and require explicit approval for C2 export outside the local trust boundary.
- C3 data is never included in ordinary export packages.
- Export itself generates an audit event.

## 4. Retention, deletion and recovery requirements

Retention periods are intentionally **not assigned here**. The Owner ratified policy that each domain uses an explicit versioned retention schedule, documented holds/exceptions, verified deletion and no silent partial deletion. Numeric durations and legal/PFE-specific schedules require domain evidence and applicable policy review; they must not be guessed.

Each domain owner must specify:
- Default retention period and configurable range.
- Legal/operational hold behavior and who may authorize it.
- Expiry scheduling and failure recovery.
- Deletion semantics for primary records, indexes, caches, replicas, exports and backups.
- Treatment of immutable audit/evidence records and any required tombstone/redaction model.
- Backup encryption, access control, restore validation and retention.
- How deletion is verified and recorded without retaining the deleted sensitive payload.

Deletion must not be represented as complete if copies remain in active indexes, caches, exports or backups covered by the deletion request. Where immutable integrity or audit requirements conflict with deletion, the conflict must be resolved by an explicit policy/ADR rather than silently ignoring either requirement.

## 5. Access and isolation requirements

- Owner is the ultimate authority; Agents receive scoped access, not implicit administrative access.
- CEO status does not grant visibility into private direct conversations or access to all memory.
- Each Agent/task has explicit data scope and purpose.
- Dashboard visibility is read permission, not action permission.
- Model provider access is a data transfer and must be policy-checked.
- Local IPC identity and service identity must be authenticated; caller-supplied actor strings are not sufficient.
- Every sensitive read, export, approval and modifying action has an auditable decision record.
- Logs and diagnostics use redacted identifiers and bounded safe detail.

## 6. Required tests

- Classification defaults and unknown-class handling.
- Secret detection/rejection in telemetry, evidence, prompts, logs, audit, UI and exports.
- Cross-Agent and cross-task isolation, including direct Owner-to-Agent conversation privacy.
- Provider allowlist and data-classification policy enforcement.
- Redaction correctness and export manifest/integrity verification.
- Retention expiry, legal hold, deletion cascade and cache/index cleanup.
- Backup/restore, access denial and auditability of export/deletion.
- Failure behavior when audit, storage, policy or secret services are unavailable.

## 7. Ratified policy baselines and remaining technical inputs

The Owner-ratified policy defaults are recorded in [Phase 4 Owner Decision Proposal](../evidence/PHASE_4_OWNER_DECISION_PROPOSAL.md) and [Phases 5–13 Owner Decision Baseline](../roadmap/PHASES_5_13_OWNER_DECISION_BASELINE.md): local-first provider handling, no C3 external transfer, explicit C2 export approval, private-by-default Agent memory, versioned retention schedules, explicit legal/operational holds, verified deletion, logically separate Audit, and fail-closed protected actions when required audit durability is unavailable.

Remaining inputs are not blanket policy approvals: numeric retention schedules; legal/PFE-specific exceptions; the physical Audit writer/store and tamper-evidence ADR; secret-store and key-recovery implementation; backup location/encryption and recovery objectives; and the exact approved sanitized-vs-synthetic PFE dataset. Until these are evidenced, retain conservative local-only handling, no C3 external transfer, no automatic raw-prompt retention, and no unreviewed C2 export.
