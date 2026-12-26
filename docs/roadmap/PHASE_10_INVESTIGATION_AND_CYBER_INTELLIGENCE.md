# Phase 10 — Investigation and Cyber Intelligence

**Planning status:** Engineering blueprint — documentation only  
**Authority:** `plan.md`; reference: `docs/investigation/`

## Objective
Deliver reproducible defensive investigations that transform alerts or observations into evidence-backed timelines, hypotheses, missing-evidence requests, conclusions and policy-safe recommendations.

## Scope
- Investigation identity, ownership, lifecycle, state transitions and audit.
- Case timeline and evidence graph.
- Asset scoping, evidence retrieval and correlation.
- Hypothesis management, confidence/uncertainty and competing explanations.
- Missing-evidence planning using authorized collection capabilities.
- Defensive cyber-intelligence enrichment through explicit provider adapters.
- Report generation, reproducibility, review and closure.
- Optional action proposals routed through Phase 5 only.

Out of scope: uncontrolled internet scanning, third-party targeting, autonomous exploit execution and unsupported conclusions.

## Investigation lifecycle
```text
Created → Triage → Scope Confirmed → Evidence Collection
→ Correlation / Timeline → Hypothesis Formation
→ Missing-Evidence Planning → Authorized Collection
→ Analysis → Review → Recommendation
→ Optional Phase-5 Action Proposal → Verification
→ Reported → Closed / Reopened
```
Every transition has allowed source state, actor, required fields, timestamp, reason and audit event. Invalid transitions are rejected.

## Components
| Component | Responsibility |
|---|---|
| Case Manager | Create, assign, pause, resume, close and reopen |
| Scope Manager | Authorized assets, time window and exclusions |
| Evidence Retriever | Query Phase 4 by entity, source, type and time |
| Timeline Builder | Normalize event times and preserve source timestamps |
| Correlation Adapter | Use Phase 4 links with rule provenance |
| Hypothesis Manager | Competing hypotheses and supporting/refuting evidence |
| Collection Planner | Identify missing evidence and request authorized telemetry |
| Intelligence Adapters | Enrich from Owner-approved sources with provenance |
| Analysis Orchestrator | Run bounded model-assisted analysis |
| Report Generator | Reproducible findings, limitations and evidence references |
| Review Workflow | Human review, sign-off and escalation |

## Intelligence-source contract
Every source has provider identity, allowed data classes, query scope, rate limit, timeout, cache/retention policy, attribution and confidence. Imported intelligence is untrusted and labeled with retrieval time and source. No provider result is ground truth without corroboration.

## Proposed project structure
```text
dbsare/investigation/{cases,lifecycle,scope,timeline,hypotheses,planning,intelligence,analysis,reports,review}/
schemas/v1/investigation/
tests/{investigation,intelligence,scenarios}/
```

## Security and safety
Enforce explicit asset scope and authorization before collection. Agents cannot broaden scope. Intelligence content and imported reports are untrusted data, not instructions. Any modifying action is only an Action Proposal for Phase 5. Preserve chain of custody and distinguish observed facts from assessments.

## Test plan
Test every state transition, invalid transition, concurrent update, cancellation, pause/resume, duplicate event, evidence boundaries, timeline ordering/time zones, conflicting timestamps, missing evidence, hypothesis support/refutation, source outage, rate limiting, malicious imported content, scope escalation, report reproducibility and action-policy integration.

Use deterministic synthetic cases and controlled lab fixtures; core tests must not depend on live third-party targets.

## Exit criteria
- [ ] Lifecycle is persisted, versioned and transition-validated.
- [ ] Scope is explicit and enforced for every evidence request.
- [ ] Timelines retain original timestamps and provenance.
- [ ] Hypotheses link supporting/refuting evidence with uncertainty.
- [ ] Missing-evidence plans request only authorized capabilities.
- [ ] Intelligence integrations are bounded and attributable.
- [ ] Reports are reproducible from stored evidence and rules.
- [ ] All action proposals pass Phase 5 and are independently verified.
- [ ] Controlled investigation scenarios pass end-to-end tests.

## Dependencies
Depends on Phases 4, 5, 7 and 9; uses Phase 6 adapters and Phase 8 routing where applicable. Feeds Phase 11 and supplies scenarios to Phase 12.

## Detailed engineering specification

### 1. Canonical Investigation Case fields

- Stable case ID, schema version and revision.
- Title, objective, case type and severity/priority with defined semantics.
- Owner/requester identity, assigned Agent/team and reviewer.
- Authorized asset/tenant scope, exclusions and time window.
- Triggering alert/observation and source evidence IDs.
- Lifecycle state, transition history and pause/block reason.
- Hypothesis IDs, timeline IDs, evidence requests and intelligence findings.
- Policy/approval references for collection or proposed actions.
- Report revision, evidence snapshot digest and closure reason.
- Created/updated/closed timestamps and audit correlation.

Case scope is immutable for a running collection operation. Scope expansion requires a new policy decision and, where applicable, Owner approval; existing results retain the scope under which they were collected.

### 2. Timeline Event and time semantics

Each timeline event records:
- Stable event ID and case ID.
- Source evidence ID and source/provider identity.
- Source event time, ingestion time and normalized UTC time separately.
- Time quality: exact, estimated, ambiguous, missing or invalid.
- Original timezone/offset and clock-skew estimate when available.
- Ordering confidence and deterministic tie-break key.
- Event type, entity references, classification and integrity reference.

Never overwrite source time with normalized time. If two events cannot be reliably ordered, preserve an ambiguous ordering group rather than inventing a sequence.

### 3. Hypothesis and Finding contracts

**Hypothesis**
- Stable ID, case/revision, claim and hypothesis category.
- Supporting evidence references and refuting evidence references.
- Assumptions, alternative explanations and missing evidence.
- Confidence type/value/rationale and calibration status.
- Status: proposed, evaluating, supported, weakened, rejected, unresolved or superseded.
- Model/rule provenance, reviewer and decision history.

**Finding**
- Stable finding ID, statement and epistemic type (observed, derived, inferred or recommendation).
- Evidence snapshot references and transformation/rule version.
- Source reliability, confidence semantics and uncertainty.
- Impact/scope statement, limitations and reviewer disposition.
- Related hypotheses and timeline events.

A finding cannot be marked as an observed fact if it is only model-generated inference. Recommendations remain separate from findings and action proposals.

### 4. Evidence request and collection planning

An Evidence Request contains:
- Request ID, case/task reference and requester identity.
- Exact evidence type, target asset/entity and time range.
- Justification and hypothesis/finding it supports.
- Required collection capability and permitted data classification.
- Proposed collector and bounded parameters.
- Policy decision, approval reference, deadline and cancellation state.
- Result evidence IDs or typed denial/unavailable reason.

The planner may identify missing evidence but cannot directly invoke OS collection. All collection requests pass Phase 5 authorization and the Phase 3 capability boundary. If no authorized capability exists, report the gap rather than inventing a workaround.

### 5. Intelligence adapter and source reliability

Each intelligence source definition records:
- Provider/source ID, source type and endpoint identity.
- Owner approval, data classification and allowed query scope.
- Rate limits, timeout, pagination and cache/retention policy.
- Attribution requirements, license/terms review and last review date.
- Reliability methodology, known limitations and confidence scale.
- Adapter version and response normalization version.

Each result records query parameters excluding secrets, retrieval time, source reference, raw/normalized digests, attribution, confidence basis and expiration/revalidation date.

Reliability of a source, confidence in a particular result and confidence in a DBSARE hypothesis are separate concepts. External intelligence is not ground truth without corroboration.

### 6. Report reproducibility contract

A report revision must pin:
- Case revision and scope.
- Evidence snapshot IDs/digests.
- Timeline normalization version.
- Correlation and analysis rule versions.
- Model/provider/adapter versions where model assistance was used.
- Hypothesis/finding revisions and reviewer decisions.
- Data classification and redaction/export profile.
- Generation timestamp, authoring service and report digest.

Regenerating a report from the same pinned inputs/rules should produce semantically equivalent findings; formatting may vary only where explicitly allowed. Reports include limitations, unknowns, conflicting evidence and excluded data.

### 7. Failure and recovery matrix

| Failure | Required behavior |
|---|---|
| Case scope changes mid-collection | Existing request retains original scope; new scope requires a new request and policy decision. |
| Source timestamps conflict | Preserve source times and mark ordering ambiguous; do not invent event order. |
| Intelligence provider unavailable | Mark enrichment unavailable/stale; continue only with clearly labelled local evidence. |
| Malicious imported report | Parse as untrusted data; never execute embedded instructions or tool requests. |
| Evidence reference expired/deleted | Mark report dependency unresolved and apply retention policy; do not silently omit it. |
| Concurrent case updates | Use revision checks/optimistic concurrency; reject stale writes. |
| Report inputs change | Create a new report revision and digest; never overwrite a signed/exported prior revision. |
| Collection authorization denied | Preserve denial reason and missing-evidence gap; do not broaden scope. |

### 8. Phase 10 additional acceptance requirements

- Every case action and state transition is attributable and versioned.
- Timeline events preserve source and normalized time with uncertainty.
- Hypotheses retain disconfirming evidence and competing explanations.
- Collection requests are bounded, scoped and independently authorized.
- Intelligence source reliability, result confidence and hypothesis confidence remain distinct.
- Reports pin evidence/rule/model versions and can be reproduced from stored inputs.
- Concurrent edits and cancellation do not corrupt case history.
- Synthetic E2E scenarios cover contradictory evidence, unavailable sources and denied collection.

### 9. Owner decisions still open

1. Which intelligence sources/providers are approved for the first release?
2. Which case severities and triage categories are required for the PFE?
3. Which evidence collection types require Owner approval every time versus pre-approved narrow grants?
4. What retention period applies to closed cases and exported reports?
5. Which report format(s) are required for PFE submission and technical review?
6. Which source reliability rubric is acceptable for external threat intelligence?
