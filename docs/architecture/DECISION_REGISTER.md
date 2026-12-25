# Architectural Decision Register

**Status:** Living register  
**Authority:** Accepted decisions are constraints. Proposed items require Owner approval.

## Accepted decisions

### ADR-001 — DBSARE is larger than its LLM
**Status:** Accepted. The model is replaceable; evidence, state, security, reasoning lifecycle, and audit belong to DBSARE.

### ADR-002 — Evidence preserves provenance
**Status:** Accepted. Evidence retains source, time, transformation history, integrity metadata, and confidence where applicable.

### ADR-003 — Brain and Memory are distinct
**Status:** Accepted. Brain represents entities/relationships in the environment; Memory represents retained context/history/outcomes.

### ADR-004 — No unrestricted autonomous shell
**Status:** Accepted. Actions pass through policy, permissions, approval, bounded execution, verification, and audit.

### ADR-005 — Documentation-first engineering
**Status:** Accepted. Architecture and contracts precede implementation. plan.md is execution authority.

### ADR-006 — GitHub is the sole project source of truth
**Status:** Accepted. Project state and implementation claims are derived from the GitHub repository. No WSL or external local copy is a competing source of truth.

## Proposed target decisions

### ADR-007 — Windows and Linux are first-class targets
Platform-specific adapters emit shared contracts; feature parity is capability-reported rather than assumed.

### ADR-008 — Hybrid Rust/Python architecture
Rust owns native/performance/security-enforcement components; Python owns AI, agents, models, reasoning, and application workflows. No blanket rewrite.

### ADR-009 — Owner is ultimate authority; CEO is an Agent
CEO coordinates but cannot grant privileges or become a mandatory interaction gateway.

### ADR-010 — Agent identity is independent of model
Model replacement does not alter Agent identity, role, permissions, or audit identity.

### ADR-011 — Universal model integration is adapter-based
Provider, model, runtime, adapter, capability, group, and assignment are separate concepts. Compatibility is tested, not assumed.

### ADR-012 — One-model operation is first-class
One available model may be assigned to CEO, who handles all supported work; the system does not invent independent models.

## Open decisions

- IPC transport and service topology.
- Exact schema serialization and compatibility tooling.
- Graph and long-term memory storage.
- Dashboard frontend framework.
- Sandbox/isolation technology.
- Initial employee and department roster.
- Model provider priority and pricing source.
- Model quality evaluation and routing policy.
- Windows privilege strategy and Linux service packaging.
- Rust/Python process boundaries per subsystem.

Each open item requires options, constraints, evidence, decision, consequences, and migration notes before acceptance.
