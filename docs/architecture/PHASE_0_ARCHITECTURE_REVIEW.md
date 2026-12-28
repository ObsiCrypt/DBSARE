# Phase 0 Architecture Review — Historical Record

> **Historical review; superseded by the approved Master Architecture and current plan.md.**
> This file is retained as a record of an earlier architecture review. Any Linux-only wording below is historical and must not be interpreted as the current platform decision. The current target is Windows + Linux.

## Historical position

The repository established a documentation-first architecture. Implementation was intentionally outside the original Phase 0 review scope.

## Retained design principles

- Separation between DBSARE and replaceable LLM backends.
- Evidence-first cybersecurity workflow.
- Explicit Brain/Memory distinction.
- Investigation lifecycle with hypotheses and verification.
- Permission and trust boundaries defined before privileged execution.
- Controlled-lab and evaluation framing.

## Risks retained for validation

- Schema/version governance.
- Storage technology choices.
- Entity identity and deduplication.
- Evidence retention and privacy.
- Model evaluation and hallucination containment.
- Resource-aware runtime selection.
- Action policy language and approval UX.
- Reproducible test fixtures and lab scenarios.

## Current authority

The approved Windows + Linux architecture, Rust/Python boundaries, contracts, and execution phases are defined by docs/MASTER_ARCHITECTURE.md, docs/architecture/DECISION_REGISTER.md, and root plan.md. Open questions must be recorded as Architectural Observations and resolved explicitly.
