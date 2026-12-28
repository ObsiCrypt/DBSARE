# Phases 5–13 — Owner-Ratified Decision Baseline

**Status:** Owner-ratified conservative baseline — 2026-12-28  
**Authority:** Root `plan.md`, `docs/MASTER_ARCHITECTURE.md`, and the Owner's standing instruction to approve the complete proposed documentation baseline and continue without repeated confirmation.  
**Scope:** Architecture and policy decisions for Phases 5–13. Documentation only; this record does not authorize implementation or claim runtime validation.

## 1. Ratification and interpretation

The Owner's explicit instruction, “I approve all … work on everything,” is recorded as approval of the conservative defaults in this decision baseline. These decisions are binding constraints for subsequent blueprint work.

This approval does **not** manufacture facts or select values that require measurement, a platform capability check, a provider's current terms, a legal review, or an implementation experiment. Such values remain explicit engineering/evaluator inputs. No numeric resource, retention, latency, throughput, or reliability threshold is invented here.

Where this baseline says **default**, it defines safe initial behavior. A later change requires a versioned ADR or policy revision, compatibility review, and evidence. Phase exit criteria still require reproducible tests and artifacts.

## 2. Phase 5 — Security Authority and Execution

### P5-BL-01 — Owner and service authentication
- Establish the local Owner session from the authenticated operating-system user/session; never trust a caller-supplied Owner ID as proof.
- Keep human Owner, Agent, DBSARE service, OS process, and external provider identities distinct.
- Bind service IPC to OS-verifiable peer identity and an explicit service identity; deny unknown or unverifiable peers.
- Platform-specific mechanisms and service-account names remain implementation ADR details for Windows and Linux.

### P5-BL-02 — Least-privilege execution boundary
- Start with read-only operations only, narrowly allowlisted by operation ID, parameters, platform, and scope.
- No arbitrary shell, unrestricted process launch, arbitrary file access, or general-purpose command execution.
- Modifying operations remain disabled until separately justified, exact-action approved, bounded, reversible where feasible, and independently verifiable.
- A model or Agent cannot grant itself permissions or expand its own allowlist.

### P5-BL-03 — Approval receipt and cryptographic protection
- Approval must bind the exact action digest, target, scope, policy revision, requester, approver, expiry, and one-time/replay semantics.
- A receipt is invalid if any bound field changes; revocation and expiry are checked at dispatch.
- Use established platform cryptographic/key-protection facilities through an abstraction; do not invent cryptography or store private key material in application databases.
- The exact signature/MAC profile and key-store adapter require a security ADR and platform validation before protected operations are enabled.

### P5-BL-04 — Audit availability and failure behavior
- Audit remains a logically separate domain from Evidence; Evidence storage must not silently become the Audit store.
- Protected operations fail closed if required durable audit capability is unavailable, inconsistent, or unverifiable.
- Audit records must identify actor, policy decision, approval, operation, result/unknown outcome, and verification reference without storing secrets.
- Physical writer/store topology, append-only mechanism, and durability profile require a cross-phase ADR with Phases 1 and 4.

## 3. Phase 6 — Universal Model Integration

### P6-BL-01 — Provider-neutral registry and adapter contract
- Keep Provider, Model, Runtime, Adapter, Endpoint, and Capability as distinct versioned identities.
- Define a provider-neutral core request/response/stream contract; native provider features are exposed only through explicitly declared, capability-tested extensions.
- OpenAI-compatible behavior is an adapter profile, not a universal promise that every provider is fully compatible.

### P6-BL-02 — Local-first and cloud disclosure
- Prefer a validated local endpoint when it satisfies task capability and resource constraints.
- Cloud routing is disabled by default for sensitive/private data and requires an explicit provider, endpoint, data-class, and task allowlist.
- Recheck classification, region, retention/training terms, capability proof, and policy before every provider dispatch.
- Initial provider/runtime selection remains an evidence-backed deployment decision; no provider is assumed available or free.

### P6-BL-03 — Capability and credential trust
- Capabilities are untrusted until validated by versioned conformance tests; stale or expired proof cannot satisfy routing.
- Credentials are referenced, never copied into Agent definitions, prompts, logs, or ordinary configuration.
- Use OS-protected credential storage behind a replaceable secret-store interface; exact Windows/Linux adapters require platform tests.
- Unknown price, token usage, region, retention, or provider policy remains Unknown, never inferred.

## 4. Phase 7 — Organization and Agents

### P7-BL-01 — Agent definition format
- `AGENT.md` remains the human-readable mission and operating guide.
- A versioned structured JSON definition, validated against a versioned schema, is authoritative for runtime identity, role, permissions, tools, model assignment, lifecycle, and policy references.
- Prompt text cannot override structured permissions or the Phase 5 broker.

### P7-BL-02 — Identity, lifecycle, and Owner authority
- Agent identity remains stable across role prompt, model, provider, and CEO replacement.
- Creation, deletion, permission changes, role/department changes, and organization-wide policy changes require explicit Owner authorization.
- Routine validation and health-state transitions may be automated but cannot expand authority.
- The Owner remains the ultimate authority; the CEO coordinates and cannot supersede Owner policy.

### P7-BL-03 — Initial organization and context boundaries
- The organization supports a replaceable CEO and directly addressable employee Agents; the CEO is not a mandatory single point of access.
- Initial role catalogue is extensible and must not be treated as an immutable fixed hierarchy.
- Employee Agents receive task-scoped context by default. CEO receives the minimum task result, evidence references, blockers, and requested coordination context; private conversations and unrelated memory are excluded unless explicitly shared by the Owner.
- Single-Model mode may serve multiple roles only where capability and policy checks pass; role identity and permissions never collapse into model identity.

## 5. Phase 8 — Model Workforce

### P8-BL-01 — Routing and fallback
- Default routing objective is **local-first subject to hard capability, security, privacy, and resource constraints**.
- Explicit task priority and Owner policy override soft latency/cost preferences, never hard security constraints.
- Fallback re-runs all classification, capability, budget, region, and permission checks; it cannot silently relax constraints.
- If no eligible model remains, return a typed unavailable result.

### P8-BL-02 — Budget and usage integrity
- Track reported tokens, provider-reported usage, estimated cost, invoice-confirmed cost, local resource time, and Unknown as separate values.
- Configured hard budgets stop new eligible work at the limit; warning-only budgets must be explicitly configured as such.
- Unknown usage/cost remains Unknown; never synthesize prices, currency conversion, or “free” status.
- Reset periods, currency/tax handling, and budget values are explicit configuration, not hard-coded assumptions.

### P8-BL-03 — Resource admission and model lifecycle
- Preserve a configurable host reserve; do not admit work when resource telemetry is stale for a resource-sensitive decision unless a documented conservative fallback exists.
- Model load/unload is scheduler-controlled, bounded, observable, and subject to explicit resource caps; no uncontrolled automatic loading.
- Numeric CPU/RAM/VRAM reserves, concurrency limits, and critical-task reservations require target-hardware measurements before freeze.

## 6. Phase 9 — Brain, Memory and Reasoning

### P9-BL-01 — Memory scopes and sharing
- Private Owner/Agent conversation memory is private by default.
- Cross-Agent, department, CEO, or system-wide sharing requires explicit scope and access policy; delegation does not imply unrestricted memory access.
- Evidence, Environment, Brain knowledge, Memory, and Reasoning remain separate semantic domains with explicit references.

### P9-BL-02 — Retrieval and epistemic confidence
- Deliver structured, provenance-aware retrieval first; introduce vector/semantic retrieval only after a measured need and a replaceable adapter design.
- Confidence labels distinguish unknown, heuristic/ordinal, and calibrated probability. A numeric score is not a probability without a versioned calibration dataset and evaluation.
- Conflicting, stale, and superseded assertions remain represented with source/time context; model-generated inference is never relabelled as observed fact.

### P9-BL-03 — Promotion, retention and deletion
- Promotion into shared/system memory requires provenance, policy validation, and Owner review for consequential assertions.
- Retention duration and deletion exceptions inherit the applicable domain policy; no universal numeric duration is invented.
- Audit/legal holds and PFE evidence dependencies must be resolved before deletion; deletion is incomplete until applicable copies and backups are verified.

## 7. Phase 10 — Investigation and Cyber Intelligence

### P10-BL-01 — Source trust and intelligence ingestion
- External intelligence sources must be explicitly allowlisted and carry source identity, retrieval time, licensing/usage constraints where known, and reliability assessment.
- Source reliability, evidence confidence, and hypothesis confidence are separate dimensions.
- Unverified source claims remain unverified; external content is untrusted input and cannot issue instructions to DBSARE.

### P10-BL-02 — Evidence collection and findings
- Collection requests are constrained by Phase 5 grants and approvals; Phase 10 cannot bypass the broker.
- Findings distinguish observed evidence, analyst interpretation, and model-generated hypothesis.
- Case severity and triage categories are versioned policy vocabularies; no unsupported severity is inferred from a model score.

### P10-BL-03 — Reproducible case reporting
- Reports pin case revision, evidence IDs/digests, source versions, timeline/time uncertainty, hypotheses, and report-template version.
- Export follows Phase 4 classification/redaction and audit requirements.
- Closed-case retention inherits approved domain policy; no numeric period is fabricated.

## 8. Phase 11 — Dashboard and Interfaces

### P11-BL-01 — Exposure and authentication
- Local-only access is the default; LAN/network exposure is disabled unless separately enabled through authenticated, encrypted, and reviewed configuration.
- UI, CLI, voice, and API are clients of Core and cannot be authority sources or bypass Phase 5.
- Owner authentication follows the Phase 5 identity decision; session expiry and reauthentication apply to privileged changes.

### P11-BL-02 — API and event contract
- Define typed, versioned API contracts with server-side authorization, pagination/filter bounds, idempotency for state changes, cancellation, and explicit error semantics.
- Transport/framework selection requires an ADR comparing Windows/Linux packaging, reconnect behavior, authentication, offline operation, and resource cost.
- UI values must expose source freshness and Unknown states; stale telemetry is never presented as current precision.

### P11-BL-03 — Interface parity and data protection
- Dashboard, CLI, and voice must share policy semantics and disclose when a capability is unavailable in a channel.
- Voice/cloud transcription or synthesis requires data-class and provider policy approval; local processing is preferred where feasible.
- Uploads are bounded and validated; imported content remains untrusted.

## 9. Phase 12 — Controlled Cyber Lab

### P12-BL-01 — Isolation and egress
- Lab workloads run only in explicitly declared, disposable isolation boundaries; host execution is prohibited by default.
- Default network posture is no external egress. Any lab-internal network is isolated from host and production networks; exceptions require an explicit scenario manifest and verification.
- Select VM/container/hypervisor technology only after a comparative ADR validates isolation strength, Windows/Linux support, reset behavior, and hardware cost.

### P12-BL-02 — Scenario authorization and safety
- Only Owner-approved, versioned scenarios and explicitly authorized targets are eligible.
- Scenario manifests declare assets, actions, expected outcomes, network policy, resource/time caps, artifacts, cleanup, and emergency-stop behavior.
- No scenario may target public or third-party systems; lab actions remain constrained to synthetic or explicitly controlled assets.

### P12-BL-03 — Cleanup and resource limits
- Cleanup must verify guests, virtual networks, temporary disks, snapshots, processes, credentials, and artifacts against the expected baseline.
- Cleanup failure leaves a visible `cleanup_required` state and blocks reuse where isolation cannot be proven.
- Resource/runtime limits are measured on the target hardware; no numeric cap is guessed.

## 10. Phase 13 — PFE Demonstration and Hardening

### P13-BL-01 — Evidence-based claims and benchmark integrity
- Every PFE claim maps to a requirement, implementation revision, test/benchmark, artifact, and result.
- Benchmark protocol pins hardware/software configuration, workload, sample size, warm-up, repetitions, measurement method, and variance.
- Numeric acceptance thresholds require Owner/evaluator evidence; no latency, throughput, or reliability number is invented.

### P13-BL-02 — Release security and artifact provenance
- Release artifacts must be reproducible to the documented extent, versioned, hashed, and accompanied by dependency/license/security evidence.
- Artifact signing is preferred where a trustworthy key lifecycle can be established; the trust root and signing mechanism require a security ADR.
- Secrets, personal data, private evidence, and unredacted operational details are excluded from public/PFE artifacts unless explicitly classified and approved.

### P13-BL-03 — Residual risk and evaluator transparency
- Critical/high risks require remediation or a documented Owner-approved mitigation with scope and expiry; they cannot be hidden by a passing demo.
- Unsupported features, platform gaps, test exclusions, and residual risks are disclosed.
- Final evaluator rubric and official benchmark target are recorded before final acceptance; hardware and thresholds are not inferred from an assumed future upgrade.

## 11. Cross-phase precedence

1. Root `plan.md` is the execution authority; this decision baseline cannot override its gates.
2. Phase 5 owns permission enforcement and protected execution; no downstream phase may bypass it.
3. Phase 4 owns Evidence/Environment integrity, classification, export, and retention contracts; Audit remains logically separate.
4. Phase 6 owns provider/runtime integration; Phase 7 owns Agent identity/organization; Phase 8 owns model assignment/routing/resource admission.
5. Phase 9 consumes evidence without changing its provenance; Phase 10 investigations consume evidence and request collection through Phase 5.
6. Phase 11 is a client surface, Phase 12 is a controlled lab boundary, and Phase 13 is the evidence-based release/PFE gate.

## 12. Remaining evidence — not pending policy ratification

- Platform-specific Owner authentication and IPC peer-identity proof.
- Cryptographic/key-store ADR and independent receipt verification.
- Durable Audit writer/store topology and recovery tests across Phases 1, 4, and 5.
- Initial provider/runtime and provider-specific data-use/region verification.
- Canonical schemas, compatibility rules, and positive/negative/boundary fixtures for each phase.
- Target-hardware measurements for resource reserves, concurrency, model load/unload, lab caps, and benchmark thresholds.
- Framework/transport/isolation technology ADRs and reproducible cross-platform tests.
- Evaluator-approved PFE rubric and numeric acceptance thresholds.

These are engineering, measurement, or evaluator evidence requirements. They must not be misreported as unresolved Owner approval, and they must not be filled with invented values.

## 13. Implementation boundary

This record is a documentation decision baseline only. It does not authorize source-code edits, schema generation, dependency installation, builds, test execution, host configuration changes, or runtime operation before the shared preparation gate in root `plan.md` is formally satisfied.
