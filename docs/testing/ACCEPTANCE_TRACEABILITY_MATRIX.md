# Acceptance and Verification Traceability Matrix — Phases 3–13

**Status:** Requirement baseline plus deterministic P3/P4/P5 and P8–13 test catalogues — execution evidence not yet claimed  
**Purpose:** Make each phase exit criterion verifiable and prevent planning documents from being mistaken for delivery evidence.

## 1. Verification status vocabulary

- **Specified:** requirement and intended verification are documented.
- **Implemented:** corresponding implementation exists in the reviewed branch.
- **Tested:** named test has executed and result is recorded.
- **Accepted:** Owner/evaluator has accepted the evidence and any residual limitations.

A requirement must not be called complete merely because it is specified or implemented. Test evidence must identify commit, platform, runtime/toolchain, test command/workflow, result and artifact.

## 2. Phase 3 — Multi-platform telemetry

| Requirement ID | Acceptance requirement | Verification method | Evidence expected |
|---|---|---|---|
| P3-AC-01 | Windows/Linux collectors emit the same versioned event semantics for equivalent supported observations | Shared schema/fixture contract tests | CI result and fixture report per OS |
| P3-AC-02 | Host/process/network/service collection is read-only and bounded | Permission/side-effect review and OS integration tests | Platform test logs and access review |
| P3-AC-03 | Timeout, truncation, permission denial and unsupported capability are distinguishable from empty success | Deterministic failure injection | Per-condition test result and event fixture |
| P3-AC-04 | Collector scheduling, cancellation, restart and shutdown are deterministic | P3-SM-001–020 lifecycle/failure-injection suite | Lifecycle, cancellation, timeout, restart and shutdown reports; detailed mapping in [Phase 3 lifecycle specification](../roadmap/PHASE_3_LIFECYCLE_SCHEDULING_AND_HARDENING.md) |
| P3-AC-05 | Malformed/oversized events are rejected or quarantined without unbounded resource use | Boundary/fuzz tests | Parser fuzz and resource-bound report |
| P3-AC-06 | Phase 3 exit criteria pass on supported Windows/Linux matrix | CI plus Owner review | CI run link, test inventory, known limitations |

**Phase 3 detailed test mapping:** [P3-SM-001–020](../roadmap/PHASE_3_LIFECYCLE_SCHEDULING_AND_HARDENING.md) specifies admission/concurrency, cancellation, deadlines, D-Bus timeout/disappearance, SCM access denial/partial enumeration, unsupported managers, all existing record/byte caps, resource load, recovery, termination, shutdown and restart. These are planned tests; do not mark them executed until run evidence is attached.

## 3. Phase 4 — Evidence and environment

| Requirement ID | Acceptance requirement | Verification method | Evidence expected |
|---|---|---|---|
| P4-AC-01 | Evidence schema, canonicalization, digest and provenance are deterministic | Golden fixtures and digest tests | Schema/fixture and integrity report |
| P4-AC-02 | Raw evidence is immutable; derived normalization/correlation is versioned and linked | Mutation and lineage tests | Before/after evidence lineage report |
| P4-AC-03 | Duplicate ingestion is idempotent and conflicting observations remain distinguishable | Replay/conflict tests | Duplicate and conflict fixtures |
| P4-AC-04 | Entity identity, relationships and temporal validity are deterministic | Entity merge/split and time-window tests | Graph consistency report |
| P4-AC-05 | Persistence, migration, backup/restore, retention, deletion and export are safe | Storage lifecycle integration tests | Migration/restore/export/deletion reports |
| P4-AC-06 | Integrity failures cannot enter trusted Brain/Investigation paths | Tamper injection and authorization tests | Negative integration test report |

**Phase 4 deterministic lifecycle test mapping:** Planned cases `P4-SM-001` through `P4-SM-020` cover ingestion bounds/integrity/idempotency, normalization, entity merge/split, correlation, export and deletion recovery. Full preconditions and expected outcomes are defined in [Phase 4 Evidence and Environment Lifecycle Specification](../evidence/PHASE_4_EVIDENCE_STATE_TRANSITIONS.md). These are planned tests, not executed results. Repository-specific source gaps, proposed test locations, migration constraints and the post-gate execution order are mapped in [Phase 4 Repository Alignment and Implementation Readiness](../evidence/PHASE_4_REPOSITORY_ALIGNMENT_AND_READINESS.md). Existing happy-path tests are regression foundations only; they do not satisfy P4-AC-01–06.

## 4. Phase 5 — Security authority and execution

| Requirement ID | Acceptance requirement | Verification method | Evidence expected |
|---|---|---|---|
| P5-AC-01 | Broker independently authenticates IPC peer/service identity | Platform-specific identity tests | Windows DACL/peer and Linux credential test reports |
| P5-AC-02 | Every operation is typed, allowlisted, bounded and deny-by-default | Operation catalogue conformance and negative tests | Catalogue review and denial matrix |
| P5-AC-03 | Approval is bound to exact actor/action/target/parameters/scope/policy revision and expiry | Mutation/replay/expiry tests | Approval conformance report |
| P5-AC-04 | No Agent, model, UI or Python path can bypass Rust final enforcement | Adversarial architecture/integration tests | Bypass-attempt test report |
| P5-AC-05 | Execution outcome is independently verified; unknown remains unknown | Fault injection at every execution boundary | Broker crash/recovery and postcondition report |
| P5-AC-06 | Required audit evidence is durable and correlated with decisions/actions | Audit crash/tamper/restore tests | Audit integrity and recovery report |

**Phase 5 deterministic lifecycle test mapping:** The detailed planned IDs `P5-SM-001` through `P5-SM-020`, expected outcomes and required evidence artifacts are defined in [Phase 5 Security Lifecycle and Transition Specification](../security/PHASE_5_SECURITY_STATE_TRANSITIONS.md). These IDs are planned verification cases only; none is marked executed or passed by this document.

## 5. Phase 6 — Universal model integration

**Deterministic test mapping:** [P6-SM test catalogue](PHASES_6_7_DETERMINISTIC_TEST_SPECIFICATION.md) defines registry identity, capability proof, adapter behavior, secret protection, data policy, usage provenance and local runtime recovery scenarios. These tests are specified only; execution evidence is not claimed.

| Requirement ID | Acceptance requirement | Verification method | Evidence expected |
|---|---|---|---|
| P6-AC-01 | Provider/model/runtime/adapter identities remain distinct and versioned | Registry schema and conformance tests | Registry contract report |
| P6-AC-02 | Capability is represented as declared/discovered/tested/degraded/unsupported with provenance | Capability fixture and runtime probe tests | Capability evidence matrix |
| P6-AC-03 | Streaming, cancellation, timeout, rate limit and normalized errors behave consistently | Adapter conformance suite | Provider/runtime conformance reports |
| P6-AC-04 | Secrets never enter logs, prompts or ordinary API responses | Canary-secret leak tests | Secret scan artifacts |
| P6-AC-05 | Data classification/provider allowlist is enforced before external transmission | Provider mock and policy tests | Denied/allowed transfer evidence |
| P6-AC-06 | Usage/cost provenance is explicit; unknown cost is not fabricated | Usage ledger contract tests | Provider/local usage reconciliation report |

## 6. Phase 7 — Organization and Agents

**Deterministic test mapping:** [P7-SM test catalogue](PHASES_6_7_DETERMINISTIC_TEST_SPECIFICATION.md) defines Agent schema/authority, identity stability, direct employee access, delegation scope, task recovery and Single-Model mode scenarios. These tests are specified only; execution evidence is not claimed.

| Requirement ID | Acceptance requirement | Verification method | Evidence expected |
|---|---|---|---|
| P7-AC-01 | Owner remains ultimate authority; CEO cannot grant permissions | Authorization invariant tests | Role/authority negative test report |
| P7-AC-02 | Agent identity remains stable across model replacement and CEO replacement | Identity/config migration tests | Before/after identity audit |
| P7-AC-03 | Owner can directly address any authorized employee without CEO mediation | Workflow integration tests | Direct-chat workflow report |
| P7-AC-04 | Delegation cannot expand scope or share private context implicitly | Property and isolation tests | Scope non-expansion and privacy report |
| P7-AC-05 | Agent/task lifecycle, cancellation, retry and recovery are deterministic | State-machine and crash-recovery tests | Lifecycle conformance report |
| P7-AC-06 | All tool/action proposals pass Phase 5 enforcement | Negative integration tests | Broker enforcement trace |

## 7. Phase 8 — Model workforce

**Deterministic test mapping:** [P8-SM test catalogue](PHASES_8_13_DETERMINISTIC_TEST_SPECIFICATION.md) defines the planned scenarios, expected outcomes and AC mapping. These tests are specified only; execution evidence is not claimed.


| Requirement ID | Acceptance requirement | Verification method | Evidence expected |
|---|---|---|---|
| P8-AC-01 | Single-Model, Multi-Model and Hybrid modes behave as specified | Mode matrix tests | Mode conformance report |
| P8-AC-02 | Manual/Group/Automatic/Hybrid assignment precedence is deterministic | Table-driven routing tests | Routing decision fixtures |
| P8-AC-03 | Shared models obey bounded concurrency and resource reservations | Load/admission tests | Scheduler/resource report |
| P8-AC-04 | Unknown/stale resource readings fail safely and do not imply capacity | Stale telemetry injection | Admission-control report |
| P8-AC-05 | Budget limits and cost provenance are enforced without inventing costs | Budget boundary and ledger reconciliation tests | Usage/cost evidence |
| P8-AC-06 | Fallback cannot cross data/provider/policy allowlists | Disallowed fallback tests | Fallback audit and denial report |

## 8. Phase 9 — Brain, Memory and reasoning

**Deterministic test mapping:** [P9-SM test catalogue](PHASES_8_13_DETERMINISTIC_TEST_SPECIFICATION.md) defines the planned scenarios, expected outcomes and AC mapping. These tests are specified only; execution evidence is not claimed.


| Requirement ID | Acceptance requirement | Verification method | Evidence expected |
|---|---|---|---|
| P9-AC-01 | Evidence, Environment, Brain, Memory and Reasoning remain semantically distinct | Contract/architecture conformance tests | Domain boundary review |
| P9-AC-02 | Every factual assertion/hypothesis links to supporting and conflicting evidence | Provenance completeness tests | Evidence lineage report |
| P9-AC-03 | Memory access is scoped by Owner/Agent/task and explicit sharing grants | Cross-scope negative tests | Isolation report |
| P9-AC-04 | Expiry/deletion covers indexes, caches and derived data according to policy | Lifecycle integration tests | Deletion cascade report |
| P9-AC-05 | Confidence distinguishes calibrated probability from heuristic/model certainty | Schema/evaluation review | Confidence semantics report |
| P9-AC-06 | Reasoning summaries are reproducible and unsupported claims are measurable | Fixed evaluation set and repeated runs | Evaluation dataset/results and variance |

## 9. Phase 10 — Investigation and cyber intelligence

**Deterministic test mapping:** [P10-SM test catalogue](PHASES_8_13_DETERMINISTIC_TEST_SPECIFICATION.md) defines the planned scenarios, expected outcomes and AC mapping. These tests are specified only; execution evidence is not claimed.


| Requirement ID | Acceptance requirement | Verification method | Evidence expected |
|---|---|---|---|
| P10-AC-01 | Investigation lifecycle enforces legal transitions and preserves revisions | State-machine tests | Lifecycle/revision report |
| P10-AC-02 | Timeline ordering preserves source time, ingestion time and uncertainty | Timestamp/ordering fixtures | Timeline consistency report |
| P10-AC-03 | Hypotheses retain competing explanations and evidence that weakens them | Contradiction fixtures | Hypothesis evaluation report |
| P10-AC-04 | Intelligence sources are attributed and reliability is not conflated with confidence | Adapter/source fixtures | Source attribution report |
| P10-AC-05 | Reports are reproducible from versioned evidence snapshots and rules | Rebuild report from immutable snapshot | Report checksum and reproducibility result |
| P10-AC-06 | Any modifying proposal remains subject to Phase 5 | Negative integration tests | Policy/broker audit trace |

## 10. Phase 11 — Dashboard and interfaces

**Deterministic test mapping:** [P11-SM test catalogue](PHASES_8_13_DETERMINISTIC_TEST_SPECIFICATION.md) defines the planned scenarios, expected outcomes and AC mapping. These tests are specified only; execution evidence is not claimed.


| Requirement ID | Acceptance requirement | Verification method | Evidence expected |
|---|---|---|---|
| P11-AC-01 | GUI, CLI and optional Voice use the same authenticated Core API semantics | Contract integration tests | Client conformance report |
| P11-AC-02 | UI session state cannot confer Agent identity or action authority | Session/authorization tests | Session boundary report |
| P11-AC-03 | Sensitive values are never exposed in ordinary reads, logs or client caches | Canary-secret and cache inspection | Leak scan report |
| P11-AC-04 | Direct Agent communication, delegation and approval show exact scope/identity | Workflow tests and usability/security review | Workflow review evidence |
| P11-AC-05 | Token/cost/hardware displays preserve source, units, freshness and Unknown state | Data provenance fixture tests | Dashboard accuracy report |
| P11-AC-06 | Interface cannot bypass broker or approval workflow | Negative endpoint/UI tests | Bypass denial report |

## 11. Phase 12 — Controlled cyber lab

**Deterministic test mapping:** [P12-SM test catalogue](PHASES_8_13_DETERMINISTIC_TEST_SPECIFICATION.md) defines the planned scenarios, expected outcomes and AC mapping. These tests are specified only; execution evidence is not claimed.


| Requirement ID | Acceptance requirement | Verification method | Evidence expected |
|---|---|---|---|
| P12-AC-01 | Only approved, lab-owned scenarios and pinned images can execute | Manifest validation and image provenance tests | Scenario approval record |
| P12-AC-02 | Egress is denied by enforceable controls, not only topology documentation | Host/network isolation tests | Packet/egress denial evidence |
| P12-AC-03 | Resource caps, emergency stop and cleanup are enforceable | Stress/abort/cleanup tests | Resource and cleanup report |
| P12-AC-04 | Snapshot/reset restores a known scenario state | Repeated reset and integrity tests | Snapshot digest and reset report |
| P12-AC-05 | Lab compromise cannot access host secrets or production assets | Escape-boundary and secret canary tests | Isolation/security report |
| P12-AC-06 | End-to-end telemetry-to-investigation outputs match scenario ground truth | Repeated deterministic scenario runs | Ground-truth comparison report |

## 12. Phase 13 — PFE demonstration and hardening

**Deterministic test mapping:** [P13-SM test catalogue](PHASES_8_13_DETERMINISTIC_TEST_SPECIFICATION.md) defines the planned scenarios, expected outcomes and AC mapping. These tests are specified only; execution evidence is not claimed.


| Requirement ID | Acceptance requirement | Verification method | Evidence expected |
|---|---|---|---|
| P13-AC-01 | Every PFE claim maps to code, tests, benchmark or explicitly stated limitation | Requirements traceability review | Signed-off traceability matrix |
| P13-AC-02 | Windows/Linux setup and demo are reproducible from documented clean environments | Independent clean setup reproduction | Environment/build logs |
| P13-AC-03 | Performance/resource claims use Owner-approved thresholds and repeatable methodology | Repeated benchmark runs and percentile analysis | Raw results, environment metadata and analysis |
| P13-AC-04 | Security findings have severity, owner, disposition and residual-risk record | Independent security review | Finding register and disposition |
| P13-AC-05 | Release artifacts include provenance, dependency/license inventory and integrity data | Release verification | SBOM, checksums, signature/provenance artifacts as selected |
| P13-AC-06 | Demo uses only safe, authorized, reproducible lab scenarios | Scenario review and full demo rehearsal | Scenario manifest and rehearsal report |

## 13. Cross-phase gate

The detailed Phase 8–13 deterministic test catalogue is maintained in [Phases 8–13 Deterministic Test Specification](PHASES_8_13_DETERMINISTIC_TEST_SPECIFICATION.md). The Phase 5–13 Owner policy baseline is recorded separately; policy ratification does not count as test execution or phase acceptance.


The blueprint gate cannot close until:
- Every requirement has an owning component and upstream/downstream dependency.
- Test IDs and artifact locations are specified in the owning phase plan.
- Numeric thresholds are approved by the Owner rather than invented by the planning document.
- Candidate technologies are either selected through an ADR or explicitly left open with a decision date/trigger.
- Every C2/C3 data flow has a classification and access/export rule.
- Critical/high security risks have a test or explicit open-risk disposition.
- Phase status distinguishes specified, implemented, tested and accepted.

This matrix defines planned verification. It does not claim tests have run or that acceptance has been granted.
