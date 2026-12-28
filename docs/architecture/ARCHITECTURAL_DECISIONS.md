# Architectural Decisions

**Canonical register:** DECISION_REGISTER.md  
**Master target architecture:** ../MASTER_ARCHITECTURE.md

This file preserves the initial foundational decisions. New target decisions and their acceptance states are maintained in DECISION_REGISTER.md.

## ADR-001 — DBSARE is larger than its LLM
**Decision:** The system architecture treats the LLM as a replaceable backend component.

## ADR-002 — Evidence has provenance
**Decision:** Evidence records preserve source, time, transformation/provenance and integrity/confidence metadata where applicable.

## ADR-003 — Brain and Memory are separate concepts
**Decision:** Brain models cyber-environment knowledge and relationships; Memory models retained experience/context/history.

## ADR-004 — No unrestricted autonomous shell
**Decision:** Actions pass through policy and permission controls.

## ADR-005 — Documentation is source of truth
**Decision:** Architecture changes are documented before or with implementation. plan.md is the execution source of truth.

## Additional target decisions

See DECISION_REGISTER.md for:
- GitHub as sole project source of truth.
- Windows + Linux target.
- Hybrid Rust/Python boundaries.
- Owner, CEO, and Employee Agent governance.
- Model-independent Agent identity.
- Universal model integration and model groups.
- Single-Model, Multi-Model, and Hybrid operating modes.

## Open decisions

See DECISION_REGISTER.md for the current authoritative open-decision list.
