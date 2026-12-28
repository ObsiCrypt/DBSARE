# Repository-Aligned Target Tree — Phases 3–13

**Status:** Repository path reconciliation refreshed on `phase-4/evidence-environment`; logical Phase 3–13 target boundaries expanded  
**Purpose:** Separate verified repository paths from proposed future module boundaries.  
**Rule:** A proposed path is not an existing directory, and a target tree does not authorize moving or rewriting current modules during the documentation-only stage.

## 1. Verified current structure

The following paths were directly confirmed in the reviewed branch:

```text
.
├── plan.md
├── pyproject.toml
├── dbsare/
│   ├── core.py
│   ├── audit.py
│   ├── config.py
│   ├── identifiers.py
│   ├── evidence.py
│   ├── storage.py
│   ├── normalization.py
│   ├── correlation.py
│   ├── brain.py
│   ├── environment.py
│   ├── memory.py
│   ├── reasoning.py
│   ├── policy.py
│   ├── investigation.py
│   ├── investigator.py
│   ├── llm.py
│   ├── cli.py
│   └── ipc/
│       ├── __init__.py
│       ├── client.py
│       └── supervisor.py  (imported by ipc/__init__.py; file existence to verify)
├── rust/
│   ├── Cargo.toml
│   ├── Cargo.lock
│   └── crates/
│       ├── foundation/
│       ├── ipc/
│       └── telemetry/
├── schemas/
│   └── v1/
│       ├── telemetry-event.schema.json
│       ├── audit-event.schema.json
│       ├── error.schema.json
│       └── health.schema.json
├── tests/
│   └── fixtures/
│       └── contracts/
└── docs/
    ├── MASTER_ARCHITECTURE.md
    ├── architecture/
    ├── evidence/
    ├── security/
    ├── roadmap/
    ├── models/
    ├── organization/
    ├── brain/
    ├── memory/
    ├── reasoning/
    ├── investigation/
    ├── dashboard/
    ├── gui/
    ├── cli/
    ├── voice/
    └── lab/
```

**Verification note:** This is a confirmed-path inventory, not a complete filesystem listing. Some directory entries above are known from canonical documentation references; not every child file or directory has been enumerated. The imported `dbsare.ipc.supervisor` path was fetched and confirmed on this branch; `rust/crates/{foundation,ipc,telemetry}/Cargo.toml` were also fetched and confirmed.

## 2. Existing module ownership and target mapping

| Current verified path | Current responsibility evidenced by source | Target phase/domain | Planning decision |
|---|---|---:|---|
| `dbsare/core.py` | Core orchestration, component composition, telemetry/evidence integration | Cross-phase Core | Retain as the orchestration entry point; split only where a bounded service boundary is justified. |
| `dbsare/evidence.py` | Evidence record/pipeline and integrity primitives | 4 | Preserve behavior; future submodules may be introduced behind compatibility imports after tests. |
| `dbsare/storage.py` | SQLite evidence persistence boundary | 4/9 | Keep the Evidence repository abstraction; Audit is logically separate by ratified P4-OD-06; physical writer/store and transaction topology require a cross-phase ADR. |
| `dbsare/normalization.py` | Evidence-to-entity normalization | 4 | Keep one authoritative normalizer; add versioned rules and provenance. |
| `dbsare/correlation.py` | Deterministic evidence correlation | 4 | Extend with rule identity/version and explicit confidence/explanation contracts. |
| `dbsare/brain.py` | In-memory entity/relationship graph | 9 (consumes Phase 4 model) | Retain as initial Brain implementation; define persistence and query contracts before structural refactor. |
| `dbsare/environment.py` | Environment facade over Brain | 4 | Keep environment semantics separate from long-term Memory. |
| `dbsare/memory.py` | Memory abstraction and categories | 9 | Define scope, retention, expiry, deletion and persistence before expanding. |
| `dbsare/reasoning.py` | Evidence-linked reasoning records and confidence checks | 9 | Define hypothesis and confidence semantics; do not treat model confidence as calibrated probability. |
| `dbsare/policy.py` | Initial fail-closed policy boundary | 5 | Preserve as policy logic; it is not the final enforcement authority. |
| `dbsare/audit.py` | Python Audit Event model | 1/4/5 | Align with Audit Event v1 and ratified fail-closed protected-action policy; durable writer/store, append-only integrity and recovery require a cross-phase ADR. |
| `dbsare/investigation.py` | Investigation state model/engine | 10 | Preserve and formalize transition contract, persistence and event history. |
| `dbsare/investigator.py` | Evidence-needs investigation planner | 10 | Keep planning distinct from execution; requests must pass Phase 5 authorization. |
| `dbsare/llm.py` | Basic model-agnostic request/response protocol | 6 | Preserve as a compatibility baseline while defining provider/runtime/capability adapters. |
| `dbsare/ipc/` | Python local IPC client and runtime supervisor package | 2/3/5/6 | Preserve the package boundary; do not replace it with a conflicting `dbsare/ipc.py` module. |
| `dbsare/cli.py` | Initial safe CLI entry points | 11 | Keep CLI as a client of Core APIs, not an independent policy/business-logic owner. |
| `rust/crates/foundation` | Shared Rust foundation primitives | 1 | Preserve as common Rust foundation. |
| `rust/crates/ipc` | Bounded Rust/Python IPC protocol and transport | 2 | Preserve protocol ownership and existing compatibility rules. |
| `rust/crates/telemetry` | Read-only Windows/Linux telemetry collection | 3 | Extend only against accepted telemetry contracts and bounded lifecycle requirements. |
| `schemas/v1/*` | Existing Telemetry, Audit, Error and Health schemas | 1/3 | Reuse and evolve through versioned compatibility changes; do not create duplicate schemas. |

## 3. Proposed future boundaries — not existing code

These are logical target domains from the phase plans. Their exact package shape remains subject to contract ownership and repository review.

| Proposed boundary | Owning phase | Existing overlap to preserve | Entry condition |
|---|---:|---|---|
| `dbsare/evidence/` and `dbsare/environment/` | 4 | `evidence.py`, `storage.py`, `normalization.py`, `correlation.py`, `environment.py`, `brain.py` | Evidence/entity schemas, storage migrations and compatibility plan accepted. |
| `dbsare/security/` plus Rust broker crate(s) | 5 | `policy.py`, `audit.py`, Rust IPC/foundation | Identity proof, Action/Approval contracts, broker threat model and audit lifecycle accepted. |
| `dbsare/models/` | 6 | `llm.py`, Phase 2 IPC supervisor | Provider/runtime/model/capability and inference contracts accepted. |
| `dbsare/organization/`, `dbsare/agent_runtime/`, `agent_definitions/` | 7 | `core.py`, model adapter boundary, policy/audit | Agent configuration, task/message/delegation schemas and lifecycle accepted. |
| `dbsare/workforce/` or equivalent scheduler boundary | 8 | Phase 6 model registry; Rust resource telemetry | Assignment, routing, reservation, budget and usage contracts accepted. |
| Brain/Memory/Reasoning service boundaries | 9 | `brain.py`, `memory.py`, `reasoning.py`, Phase 4 evidence | Knowledge/memory/hypothesis schemas and isolation/retention rules accepted. |
| Investigation service boundary | 10 | `investigation.py`, `investigator.py` | Investigation state machine, timeline and report contracts accepted. |
| API/dashboard/GUI/voice clients | 11 | `cli.py`, `core.py`, existing interface docs | Authenticated Core API and event contracts accepted; framework ADR completed. |
| Lab orchestrator and scenario/evaluation packages | 12 | Existing lab documentation and synthetic fixtures | Isolation technology ADR, threat model and scenario contracts accepted. |
| Benchmark/security/release evidence packages | 13 | CI, tests, Phase 12 scenario artifacts | Measurable acceptance thresholds and artifact provenance contract accepted. |

### 3.1 Proposed complete logical target tree — not current filesystem

The following is the intended logical organization after the preparation gate and phase-specific implementation approvals. It is deliberately a target, not a claim that these directories/files exist today. Existing flat modules remain authoritative until a tested migration is approved.

```text
DBSARE/
├── plan.md
├── README.md
├── pyproject.toml
├── schemas/
│   └── v1/                         # Existing shared envelopes; versioned evolution only
├── dbsare/
│   ├── core.py                     # Existing Core composition/orchestration
│   ├── config.py
│   ├── identifiers.py
│   ├── ipc/                        # Existing Python IPC client/supervisor package
│   ├── evidence.py                 # Existing; future evidence/ subpackage only after parity
│   ├── storage.py                  # Evidence repository adapter; Audit is separate
│   ├── normalization.py
│   ├── correlation.py
│   ├── environment.py
│   ├── audit.py                    # Audit domain model; physical writer TBD by ADR
│   ├── policy.py                   # Existing policy foundation; not final enforcement
│   ├── security/                   # Phase 5: identity, grants, approvals, operation registry
│   ├── models/                     # Phase 6: provider/model/runtime/adapter/capability/inference
│   ├── organization/               # Phase 7: Agent registry, definitions, roles, departments
│   ├── agent_runtime/              # Phase 7: task, message, delegation and execution loop
│   ├── workforce/                  # Phase 8: groups, assignments, router, scheduler, reservations
│   ├── brain/                      # Phase 9: entities, relationships, assertions, knowledge
│   ├── memory/                     # Phase 9: scopes, retention, retrieval, deletion
│   ├── reasoning/                  # Phase 9: hypotheses, confidence, evaluation summaries
│   ├── investigation/              # Phase 10: cases, timeline, evidence requests, findings, reports
│   ├── intelligence/               # Phase 10: source registry and provider adapters
│   ├── api/                        # Phase 11: authenticated Core API and event projection
│   ├── cli.py                      # Existing CLI retained as a Core API client
│   ├── dashboard/                  # Phase 11 client; framework intentionally not selected
│   ├── voice/                      # Optional Phase 11 client; provider/local policy gated
│   ├── lab/                        # Phase 12: manifest, controller, isolation, cleanup, artifacts
│   └── evaluation/                 # Phase 13: benchmarks, findings, release/PFE evidence
├── rust/
│   ├── crates/
│   │   ├── foundation/             # Existing
│   │   ├── ipc/                    # Existing
│   │   ├── telemetry/              # Existing
│   │   └── security-broker/        # Proposed only if native final enforcement boundary is justified
├── tests/
│   ├── fixtures/
│   │   └── contracts/
│   ├── unit/
│   ├── contract/
│   ├── integration/
│   ├── security/
│   ├── platform/
│   ├── lab/
│   └── evaluation/
└── docs/
    ├── architecture/
    ├── evidence/
    ├── security/
    ├── models/
    ├── organization/
    ├── brain/
    ├── memory/
    ├── reasoning/
    ├── investigation/
    ├── dashboard/
    ├── gui/
    ├── cli/
    ├── voice/
    ├── lab/
    ├── roadmap/
    └── testing/
```

#### Target-tree constraints

- The proposed security-broker crate is not approved for creation until a Phase 5 ADR proves its native enforcement boundary and compatibility with the existing IPC crate.
- Existing flat Python modules are preserved until contract parity, import compatibility, migration/rollback and platform tests pass.
- Dashboard framework, API transport, voice stack, lab isolation technology, Audit physical store and graph engine remain technology ADRs; directory names do not preselect them.
- The tests/ layout is a logical test ownership map. Actual test paths must be verified before migration or file movement.
- Schema directories remain versioned. Markdown field drafts do not become runtime schemas automatically.

## 4. Migration and compatibility rules

1. Do not move current flat modules simply to match a proposed tree.
2. Preserve public imports and current tests while introducing any future package boundary.
3. A module has exactly one authoritative semantic owner; avoid parallel implementations in old and new locations.
4. Use thin compatibility facades only when a staged migration requires them; define their removal condition.
5. Keep Rust and Python responsibilities explicit. Shared contracts, not mirrored business logic, are the integration boundary.
6. Do not create a new Rust crate until native OS integration, measured performance/resource benefit, isolation or final security enforcement justifies it.
7. Database schema changes require an explicit migration, rollback and backup/restore plan.
8. Every structural migration requires tests proving parity, import compatibility, data compatibility and Windows/Linux behavior.

## 5. Remaining path verification

Confirmed in this review: `dbsare/ipc/supervisor.py` and the manifests for the three existing Rust crates (`foundation`, `ipc`, `telemetry`). Still requiring a complete repository tree/source inventory before any structural migration:
- Full `dbsare/` package inventory, provider adapter modules and all imports/entry points.
- Full Rust crate source/module inventory and platform-specific modules.
- Exact Python/Rust/IPC/integration test paths and fixture inventory.
- Existing migrations, schema validators, generated artifacts and CI workflows.
- Whether GUI/dashboard/voice/lab directories contain implementation or documentation only.

No proposed path in Section 3.1 is treated as existing until individually verified.

## 6. Current decision

The current repository already has meaningful Python foundations and three Rust crates. The target architecture must evolve those foundations rather than assume a blank repository or impose a wholesale directory rewrite. The proposed phase trees remain design targets until the open path verification and compatibility plan are complete.

Documentation-only preparation; no source code or filesystem structure was changed by this document.
