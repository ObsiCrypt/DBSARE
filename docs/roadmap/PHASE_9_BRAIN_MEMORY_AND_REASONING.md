# Phase 9 — Brain, Memory and Reasoning

**Planning status:** Engineering blueprint — documentation only  
**Authority:** `plan.md`; references: `docs/brain/`, `docs/memory/`, `docs/reasoning/`

## Objective
Build a traceable knowledge and reasoning layer that distinguishes observed facts, derived relationships, hypotheses, inferences, recommendations and verified outcomes. Memory is deliberate retention, not a substitute for Evidence or a model context window.

## Domain separation
- **Evidence:** immutable source observations with provenance and integrity.
- **Environment Model:** time-aware observed assets, services, processes, identities and relationships.
- **Brain:** structured entities and typed relationships derived from evidence.
- **Memory:** selected retained context, validated outcomes, preferences/configuration and investigation history.
- **Reasoning:** evidence-linked hypotheses, confidence, uncertainty and decision summaries.
- **Audit:** append-oriented record of access, decisions, approvals and outcomes.

These domains may share storage technology but retain separate schemas, access policies and lifecycles.

## Brain and knowledge model
Define stable entity types and IDs, typed directed relationships, source evidence references, observed-validity intervals, confidence, provenance and supersession. Entity resolution must be explainable and reversible. Conflicting observations remain represented with source/time context rather than silently overwritten.

Graph database selection remains open. Begin with current abstractions and SQLite where sufficient; benchmark traversals and writes before introducing a dedicated graph engine.

## Memory lifecycle
Candidate → Validate → Classify → Deduplicate → Apply retention/consent policy → Persist → Retrieve with scope → Update/supersede/expire → Audit.

Categories: short-term task context, long-term operational context, validated cybersecurity knowledge, environment snapshots, investigation history, and Owner-approved preferences/configuration. Do not persist secrets or sensitive content without explicit policy. Do not promote uncertain hypotheses to permanent facts.

Initial learning means validated knowledge and memory updates. Automatic model-weight training/fine-tuning is out of scope unless separately approved.

## Reasoning contract
A reasoning result includes task/investigation ID, evidence IDs, facts, derived relationships, hypotheses, assumptions, confidence semantics, uncertainty, missing evidence, conclusion, recommendation, model/version provenance and validation state. It must not expose private model chain-of-thought; provide an auditable decision summary instead.

Confidence must have defined semantics and calibration/evaluation rules. Numeric scores without calibration are not probabilities. Unknown and conflicting evidence remain explicit.

## Proposed project structure
```text
dbsare/{brain/{entities,relationships,resolution,queries},memory/{lifecycle,classification,retention,retrieval,repository},reasoning/{hypotheses,confidence,evidence_selection,summaries,evaluation}}/
schemas/v1/knowledge/
tests/{brain,memory,reasoning}/
```

## Test and evaluation plan
Test entity identity, relationship validity, temporal updates, conflicting evidence, provenance, deterministic queries, memory deduplication, retention/expiry, deletion, scoped retrieval, cross-Agent isolation, confidence calibration, unsupported conclusion rejection and investigation replay.

Evaluate entity/relationship accuracy, retrieval precision/recall, hypothesis usefulness, confidence calibration, hallucinated facts, traceability, retention correctness and resource use on fixed scenarios.

## Exit criteria
- [ ] Facts, hypotheses, inferences, recommendations and verified outcomes are distinct.
- [ ] Every derived claim links to source evidence and transformation/rule provenance.
- [ ] Conflicts and uncertainty are explicit.
- [ ] Brain lifecycle is deterministic and testable.
- [ ] Memory retention, scope, deletion, expiry and retrieval controls pass.
- [ ] Cross-Agent data isolation is verified.
- [ ] Reasoning summaries are reproducible and evaluated.
- [ ] Storage performance and migration/backup behavior are measured.

## Dependencies
Depends on Phase 4 evidence/environment and Phase 7 Agent/task identity. Uses Phase 8 routing metadata where relevant. Supplies traceable knowledge to Phases 10 and 11.

## Detailed engineering specification

### 1. Canonical knowledge entities

**Knowledge Entity**
- Stable entity ID and entity type.
- Canonical label plus observed aliases.
- Scope/tenant/Agent visibility.
- First-seen and last-seen timestamps with source-time uncertainty.
- Current validity state and supersession reference.
- Evidence references and entity-resolution rule/version.
- Classification and access policy.

**Knowledge Relationship**
- Stable relationship ID, typed directed predicate, source/target entity IDs.
- Valid-from/valid-to and observed-at timestamps.
- Evidence references, derivation rule/version and confidence semantics.
- Status: current, historical, disputed or superseded.
- Relationship cardinality and allowed endpoint types.

**Knowledge Assertion**
- Assertion ID, subject/predicate/object or typed claim.
- Epistemic class: observed, normalized, inferred, hypothesis, recommendation or verified outcome.
- Supporting and contradicting evidence references.
- Source reliability, confidence type/value, assumptions and uncertainty.
- Scope, classification, creation time and review/expiry condition.

**Memory Item**
- Stable memory ID, owner scope (Owner/Agent/department/task/system), category and purpose.
- Content or structured reference, source evidence/assertion IDs and provenance.
- Classification, sensitivity, consent/approval reference where required.
- Created, last-accessed, expiry and retention-policy version.
- Validation state, confidence semantics, deduplication key and supersession links.
- Access policy, deletion state and derived-index references.

**Hypothesis**
- Hypothesis ID, investigation/task reference, claim and status.
- Supporting/contradicting evidence and alternative hypotheses.
- Assumptions, missing evidence, confidence semantics and evaluation method.
- Model/rule provenance, reviewer and decision history.

### 2. Epistemic and confidence semantics

Do not use one generic confidence number for every knowledge object.

- **Observed:** directly present in a source record; confidence concerns source integrity/collection reliability, not truth of interpretation.
- **Normalized:** transformed from a source using a versioned deterministic rule; confidence concerns mapping quality.
- **Inferred:** derived from multiple observations/rules; must expose derivation and assumptions.
- **Hypothesis:** provisional explanation; must retain competing hypotheses and disconfirming evidence.
- **Recommendation:** proposed action/next step; not a factual assertion and not authority to execute.
- **Verified outcome:** postcondition confirmed by independent evidence or an explicitly approved verification procedure.

Every numeric confidence field must declare its meaning, scale, calibration source and applicable population. Model-reported self-confidence is metadata only and must not be treated as calibrated probability. If no defensible calibration exists, use qualitative/ordinal confidence with explicit rationale or mark it unknown.

### 3. Memory scopes and access

- Owner memory is private to the Owner unless explicitly shared.
- Agent memory is private to that Agent by default.
- Task memory is visible only to participants granted that task scope.
- Department memory requires explicit membership and policy.
- Shared/system memory requires an explicit promotion rule and provenance.
- CEO role does not imply blanket access to all employee memories or private Owner conversations.
- Delegation transfers only the minimum selected context, with source references and access scope.
- Memory retrieval is a sensitive read and must be policy-checked/auditable at the configured granularity.

### 4. Retrieval and context construction

Retrieval must be explainable and bounded:
1. Authenticate requesting Agent/task and resolve permitted memory scopes.
2. Filter by classification, validity, retention, expiry and access grants.
3. Apply deterministic metadata/time/source filters before semantic ranking.
4. Rank by task relevance, recency, source reliability, validation state and configured importance.
5. Preserve conflicting/contradictory results rather than collapsing them.
6. Enforce a token/context budget without silently dropping provenance.
7. Return memory/evidence references and a reason summary for selected and excluded items.
8. Record the retrieval policy/version and data sent to a provider, without logging secret content.

The vector/embedding store is an index, not the system of record. Every retrieved chunk must resolve to a canonical memory/evidence record and inherit its access policy and deletion state.

### 5. Lifecycle and promotion rules

- New content enters as a candidate, not trusted long-term memory.
- Validate schema, provenance, classification, source trust and scope before retention.
- Deduplicate using stable source/content semantics; preserve separate observations when source/time differs materially.
- Promote a hypothesis or model-generated summary only through an explicit validation rule or Owner-approved review.
- Update creates a new revision/supersession link; historical evidence is not overwritten.
- Expiry and deletion propagate to embeddings, search indexes, caches, summaries and dependent derived artifacts according to the retention policy.
- Backup and legal/operational holds must be visible; deletion is not complete while covered copies remain.
- Secret material is never retained as ordinary Memory.

### 6. Evaluation plan

Use fixed, versioned datasets and scenario suites with expected evidence links. Measure:
- Entity resolution precision/recall and false merge/split rate.
- Relationship extraction precision/recall and temporal correctness.
- Retrieval precision/recall, ranking quality and scope leakage rate.
- Provenance completeness and evidence-link resolution rate.
- Hypothesis usefulness and retention of disconfirming evidence.
- Confidence calibration (only where statistical calibration is justified).
- Unsupported-claim rate and contradiction handling.
- Deletion/expiry propagation correctness.
- Latency, storage growth and CPU/RAM/VRAM impact under representative hardware limits.

Report sample size, dataset version, scoring method, repeated-run variance and known bias. A single demonstration is not an evaluation result.

### 7. Failure and recovery matrix

| Failure | Required behavior |
|---|---|
| Evidence source is deleted/expired | Re-evaluate dependent derived claims; preserve only policy-approved tombstone/provenance metadata. |
| Entity merge is later found incorrect | Create reversible split/revision; do not erase source identities or evidence lineage. |
| Retrieval index is stale | Rebuild from canonical records; do not treat index-only content as authoritative. |
| Memory store unavailable | Do not silently create untracked persistent memory; continue only with explicit transient-context behavior. |
| Conflicting evidence appears | Preserve conflict and mark assertion disputed/uncertain; do not auto-select a preferred truth without a rule. |
| Deletion fails for an index/cache | Mark deletion_pending and report incomplete status; retry and verify. |
| Model produces unsupported fact | Keep as hypothesis/candidate; require evidence or review before promotion. |
| Cross-Agent scope cannot be resolved | Deny retrieval rather than widen access. |

### 8. Phase 9 additional acceptance requirements

- Every retained memory item has scope, classification, provenance and retention metadata.
- No Agent can retrieve another Agent's private memory without an explicit grant.
- CEO replacement and model replacement do not change memory ownership or access scope.
- Embedding/vector indexes never become authoritative stores.
- Conflicting and superseded assertions remain explainable and queryable under policy.
- Deletion/expiry propagates to active derived indexes and caches, with verifiable completion state.
- Reasoning summaries expose evidence, assumptions, uncertainty and conclusion but do not expose private chain-of-thought.
- Evaluation is repeatable and reports data version, method, sample size and variance.

### 9. Owner-ratified baseline and remaining engineering evidence

The private-by-default memory scope, structured retrieval first, explicit epistemic semantics, Owner review for consequential shared-memory promotion, and policy-governed deletion baselines are ratified in [Phases 5–13 Owner Decision Baseline](PHASES_5_13_OWNER_DECISION_BASELINE.md). Remaining work is memory-class schema, scope/ACL fixtures, calibrated evaluation datasets if probabilities are claimed, retention-policy integration, embedding/runtime ADRs if vector retrieval is later justified, and deletion/backup verification.
