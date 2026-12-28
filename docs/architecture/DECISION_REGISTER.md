# Architectural Decision Register

**Status:** Living register  
**Authority:** Accepted decisions are constraints. Proposed items require Owner approval.  
**Owner approval:** Master target architecture approved on 2026-12-25.

## ADR-014 — Local IPC Transport
**Status:** Accepted for Phase 2 implementation. Linux Unix domain sockets; Windows named pipes; Rust `interprocess` listener; Python native client adapters; 4-byte big-endian JSON framing; OS-level peer access controls. See [ADR-014](ADR-014-LOCAL-IPC-TRANSPORT.md).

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
**Status:** Accepted. Project state and implementation claims are derived from the GitHub repository. No external local copy is a competing source of truth.

## Accepted target decisions

The following target decisions were explicitly approved by the Owner on 2026-12-25 and are now architectural constraints.

### ADR-007 — Windows and Linux are first-class targets
**Status:** Accepted — Owner approved 2026-12-25. Platform-specific adapters emit shared contracts; feature parity is capability-reported rather than assumed.

### ADR-008 — Hybrid Rust/Python architecture
**Status:** Accepted — Owner approved 2026-12-25. Rust owns native/performance/security-enforcement components; Python owns AI, agents, models, reasoning, and application workflows. No blanket rewrite.

### ADR-009 — Owner is ultimate authority; CEO is an Agent
**Status:** Accepted — Owner approved 2026-12-25. CEO coordinates but cannot grant privileges or become a mandatory interaction gateway.

### ADR-010 — Agent identity is independent of model
**Status:** Accepted — Owner approved 2026-12-25. Model replacement does not alter Agent identity, role, permissions, or audit identity.

### ADR-011 — Universal model integration is adapter-based
**Status:** Accepted — Owner approved 2026-12-25. Provider, model, runtime, adapter, capability, group, and assignment are separate concepts. Compatibility is tested, not assumed.

### ADR-012 — One-model operation is first-class
**Status:** Accepted — Owner approved 2026-12-25. One available model may be assigned to CEO, who handles all supported work; the system does not invent independent models.

### ADR-013 — Phase 1 shared foundation defaults
**Status:** Accepted for implementation — Owner authorized Phase 1 implementation on 2026-12-25. UUIDv4 identifiers, ContextVar correlation, JSON Schema Draft 2020-12 artifacts, layered portable configuration, standard-library JSON logging with redaction, stable error envelopes, health semantics, and explicit lifecycle states. See [ADR-013](ADR-013-PHASE-1-FOUNDATION.md).

## Open decisions

- IPC transport and service topology.
- Compatibility tooling and migration policy for future contract families beyond Error/Audit Event v1.
- Graph and long-term memory storage.
- Dashboard frontend framework.
- Sandbox/isolation technology.
- Initial employee and department roster.
- Model provider priority and pricing source.
- Model quality evaluation and routing policy.
- Windows privilege strategy and Linux service packaging.
- Rust/Python process boundaries per subsystem.
- Phase 2 protocol details: authentication challenge policy beyond OS peer identity, connection concurrency limits, and timeout values.

Each open item requires options, constraints, evidence, decision, consequences, and migration notes before acceptance.
