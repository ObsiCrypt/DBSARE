# Phase 8 — Model Workforce

**Planning status:** Engineering blueprint — documentation only  
**Authority:** `plan.md`; architecture: `docs/models/MODEL_GROUPS_AND_ASSIGNMENTS.md`

## Objective
Manage available models as a shared, resource-constrained workforce serving Agents and task classes under Owner-defined policies. Support Manual, Group, Automatic and Hybrid assignment while preserving Single-Model, Multi-Model and Hybrid operating modes.

## Core concepts
- Model Group: eligible references to registered models, not duplicate model instances.
- Assignment: versioned link from Agent, role, department, task class or service to a model or group.
- Routing Policy: deterministic constraints and priorities for selecting an eligible candidate.
- Scheduler: bounded queues, admission control, concurrency, priorities, cancellation and resource reservation.
- Budget: token, cost, request, time and resource ceilings at provider/model/Agent/department/system levels.
- Fallback: explicit alternate candidates; never silently expand the approved allowlist.

## Assignment precedence
Resolve deterministically: explicit Owner assignment → Agent assignment → role assignment → department default → system default. Explicit deny constraints, privacy restrictions, budget limits and capability requirements override candidate selection. Record policy version and eligible candidates for every decision.

## Operating modes
- **Single-Model:** one model assigned to CEO; CEO handles supported workflows. No fake model copies or independent model workers.
- **Multi-Model:** specialized Agents may use dedicated or shared models.
- **Hybrid:** CEO coordinates and selected specialists use model pools.
A model may serve multiple Agents; Agent identity and permissions remain independent of the model.

## Routing and resource scheduling
Consider required capability, task class, context size, modality, model health, latency target, quality profile, data classification, rate limits, budget, local CPU/RAM/GPU/VRAM, load state, queue depth and concurrency. If no eligible model exists, return a typed unavailable result.

Use bounded queues, per-model concurrency, weighted priorities, deadlines, cancellation, memory/VRAM reservations, lazy load/unload and admission control. Never overcommit hardware based on optimistic estimates.

## Budget and usage semantics
Track requests, tokens where reported, latency, local resource time, provider usage, estimated cost, invoice-confirmed cost and Unknown separately. Budgets may warn or hard-stop according to Owner policy. Never fabricate prices or assume a provider remains free.

## Proposed project structure
```text
dbsare/workforce/{groups,assignments,routing,scheduler,budgets,fallback,telemetry}/
schemas/v1/workforce/
tests/{unit, integration, scenarios}/workforce/
```

## Test plan
Test assignment precedence, deny override, capability mismatch, no eligible model, health changes, fallback loops, rate limits, budget exhaustion, concurrency, starvation, cancellation, model load/unload, shared-model contention, resource admission, usage provenance, deterministic routing and all operating modes.

## Exit criteria
- [ ] Groups and assignments are persistent, versioned and Owner-configurable.
- [ ] Manual, Group, Automatic and Hybrid assignment work under explicit allowlists.
- [ ] Single-Model, Multi-Model and Hybrid scenarios pass.
- [ ] Routing is capability-, privacy-, health-, budget- and resource-aware.
- [ ] Shared models stay within concurrency and resource limits.
- [ ] Fallback is bounded, auditable and cannot bypass policy.
- [ ] Usage and costs preserve source/provenance distinctions.
- [ ] Deterministic scheduling and failure tests pass.

## Dependencies
Depends on Phase 6 registry/adapters and Phase 7 Agent identities/tasks. Provides assignments, routing and resource telemetry to Phases 9–11.
