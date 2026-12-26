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
