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
