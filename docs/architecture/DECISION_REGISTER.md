# Architectural Decision Register

**Status:** Living register  
**Authority:** Accepted architectural decisions and Owner-ratified phase baselines are binding constraints. Technical/evaluator inputs remain open until evidenced.  
**Owner approval:** Master target architecture approved on 2026-12-25; Phase 4 and Phase 5–13 conservative decision baselines ratified on 2026-12-28.

## ADR-014 — Local IPC Transport
**Status:** Accepted and implemented for the Phase 2 observe-only boundary. Linux Unix domain sockets; Windows named pipes; Rust `interprocess` listener; Python native client adapters; 4-byte big-endian JSON framing; OS-level peer access controls. See [ADR-014](ADR-014-LOCAL-IPC-TRANSPORT.md).

## ADR-015 — Multi-Platform Telemetry Event Contract
**Status:** Accepted; initial Phase 3 implementation is present. Rust owns read-only Windows/Linux collection and emits the shared, provenance-bearing Telemetry Event v1 contract. Host, process, network-interface snapshots and Windows SCM/Linux systemd D-Bus service enumeration are implemented in the current repository baseline. Live timeout/permission-denial, resource-load and collector lifecycle/restart acceptance remains open. See [ADR-015](ADR-015-TELEMETRY-EVENT-CONTRACT.md).

### ADR-016 — Rust Toolchain and MSRV Baseline

**Status:** Accepted. The Rust workspace and Windows/Linux CI pin Rust 1.89.0 to support bounded systemd D-Bus calls through zbus 5.12.0. See [ADR-016](ADR-016-RUST-TOOLCHAIN-BASELINE.md).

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

## Owner-ratified phase decision baselines — 2026-12-28

### Phase 4 — Evidence and Environment
**Status:** P4-OD-01–08 ratified. The accepted baselines cover deterministic canonical JSON/SHA-256 integrity checking (not source authentication), bounded Telemetry Event v1/JSON imports, telemetry-compatible entity identity boundaries, versioned retention/verified deletion, measured blob-store promotion, logically separate Audit with fail-closed protected-action dependency, local-only/redacted export by default, and deterministic evidence-pinned correlation with explicitly labelled confidence. See [Phase 4 Owner Decision Proposal](../evidence/PHASE_4_OWNER_DECISION_PROPOSAL.md).

### Phases 5–13 — Security, models, organization, workforce, reasoning, investigation, interfaces, lab and PFE
**Status:** Conservative policy baseline ratified. The Owner accepted local-first provider routing with explicit cloud allowlists, least-privilege Phase 5 enforcement, Owner authority and stable Agent identity, structured JSON runtime Agent definitions alongside `AGENT.md`, private-by-default memory, deterministic resource/budget constraints, Phase 5-gated evidence collection, local-only dashboard exposure by default, disposable/no-egress lab isolation, and evidence-based PFE/release claims. See [Phases 5–13 Owner Decision Baseline](../roadmap/PHASES_5_13_OWNER_DECISION_BASELINE.md).

**Boundary:** Ratification does not choose unmeasured thresholds, initial provider/runtime, cryptographic/key-store adapters, physical Audit topology, GUI/transport framework, lab isolation technology, or evaluator-owned PFE values. These remain technical ADR, deployment, measurement, or evaluator evidence items—not pending approval of the accepted conservative policy.

## Open technical decisions and evidence

- Compatibility tooling and migration policy for future contract families beyond Error/Audit Event v1.
- Graph and long-term memory storage.
- Dashboard frontend framework.
- Sandbox/isolation technology.
- Initial employee and department roster.
- Initial provider/runtime selection and verified pricing source.
- Model quality evaluation datasets and the detailed soft-ranking profile within the ratified local-first/hard-constraint policy.
- Windows privilege strategy and Linux service packaging.
- Rust/Python process boundaries per subsystem.
- Future multi-version IPC negotiation and process-instance authentication beyond the OS-user trust principal.
- Service discovery is implemented for Windows SCM and Linux systemd D-Bus with explicit capability events; deterministic timeout/truncation/permission-denial coverage remains open.
- Telemetry retention, scheduling cadence, and stable host identity policy.

Each open item requires options, constraints, evidence, decision, consequences, and migration notes before acceptance.
