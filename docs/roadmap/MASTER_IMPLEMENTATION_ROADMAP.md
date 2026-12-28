# Master Implementation Roadmap

**Status:** Approved execution sequence  
**Source of truth:** ../../plan.md

This roadmap mirrors the approved Phase 0–13 sequence in the root plan.md. The root plan remains authoritative if any discrepancy is found.

## Phase 0 — Architecture consolidation
Deliver: Master Architecture, plan, ADR register, language boundaries, platform architecture, organization, model architecture, security model, dashboard requirements, testing strategy. Reconcile legacy documents and status claims.

Exit: Owner-approved architecture and canonical documentation aligned. Any remaining implementation-level gaps are tracked as remediation or phase work, not misreported as completed implementation.

## Phase 1 — Shared foundation
Deliver: package/build conventions, structured config, logging, IDs/correlation, schema versioning, health model, error taxonomy, test conventions.

Exit: reproducible Python and Rust builds/tests; no runtime feature claimed without evidence.

## Phase 2 — Rust/Python boundary
**Status: Complete — Windows/Linux CI validated for the local observe-only scope.**

Deliver: contract definitions, Linux UDS and Windows named-pipe transport, OS peer controls, versioned envelopes, bounded framing/I/O, backpressure, idempotency, and Core-managed Rust runtime lifecycle.

Exit evidence: Python, Rust, and Rust–Python IPC workflows pass on Windows/Linux. Unsupported schema versions and malformed/oversized frames are rejected. Future multi-version negotiation and cross-account Windows DACL denial testing remain hardening follow-ups.

## Phase 3 — Multi-platform telemetry
**Status: In progress — event contract accepted; collector implementation underway.**

Deliver: minimal read-only host/process/service/network telemetry on Linux and Windows, capability discovery, collector health. See `PHASE_3_MULTI_PLATFORM_TELEMETRY.md`.

Exit: normalized events pass the same schema tests on both platforms with provenance and source identity.

## Phase 4 — Evidence and environment
Deliver: raw evidence references, normalization, provenance, integrity, evidence store interface, environment entities, deterministic correlation.

Exit: reproducible evidence-to-environment flow and integrity verification.

## Phase 5 — Security authority and execution
Deliver: permission schema, policy semantics, Rust enforcement broker, approval receipts, allowlisted read-only operations first, audit and verification.

Exit: deny-by-default and tested bypass resistance; no unrestricted shell.

## Phase 6 — Universal model integration
Deliver: provider/model/runtime registry, adapter interface, capability profiles, local and cloud adapters selected by Owner, health and error handling.

Exit: at least one local and one cloud-compatible adapter pass the same contract suite; support claims match tested capabilities.

## Phase 7 — Organization and agents
Deliver: Owner, CEO, employee definitions, task lifecycle, direct messaging, delegation, scoped context, audit identity, approval workflow.

Exit: Single-Model mode works with one model assigned to CEO; agents cannot grant permissions.

## Phase 8 — Model workforce
Deliver: model groups, assignment precedence, routing, fallback, shared models, budgets, token usage, resource-aware scheduling.

Exit: Single-Model, Multi-Model, and Hybrid scenarios pass deterministic tests.

## Phase 9 — Brain, Memory and reasoning
Deliver: entity/relationship model, memory lifecycle, evidence-grounded reasoning, confidence semantics, validated outcome retention.

Exit: facts, hypotheses, inferences, recommendations, and verified outcomes remain distinguishable and traceable.

## Phase 10 — Investigation and cyber intelligence
Deliver: investigation state machine, missing-evidence planning, defensive workflows, threat-intelligence and forensic integrations behind explicit boundaries.

Exit: reproducible controlled investigation with traceable evidence and conclusions.

## Phase 11 — Dashboard and interfaces
Deliver: management dashboard, agent workspace, CLI and optional voice adapters using shared APIs.

Exit: UI cannot bypass policy; state and audit match backend.

## Phase 12 — Controlled cyber lab
Deliver: isolated attacker simulator, victim systems, telemetry, scenarios, reset scripts, reproducible evaluation.

Exit: repeatable end-to-end defensive scenarios with no third-party target dependency.

## Phase 13 — PFE demonstration and hardening
Deliver: performance baselines, security evaluation, failure recovery, documentation, reproducible setup and demo.

Exit: documented acceptance criteria pass and limitations are explicit.

## Sequencing rule

Phases may overlap only where contracts and dependencies are stable. Do not parallelize work that changes the same schema or authority boundary without an agreed owner and review.
