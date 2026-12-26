# Phase 6 — Universal Model Integration

**Planning status:** Engineering blueprint — documentation only  
**Authority:** `plan.md`; architecture: `docs/models/UNIVERSAL_MODEL_ARCHITECTURE.md`  
**Implementation status:** Basic LLM protocol/OpenAI-compatible backend exists; universal registry and capability-aware runtime routing are not complete.

## 1. Objective

Provide a provider-neutral integration layer for Owner-selected local and cloud models. DBSARE Agents and Core workflows must depend on stable model contracts, not vendor SDKs or one inference runtime.

## 2. Domain model

Keep these concepts separate:
- Provider: organization/service or local host.
- Model: logical model identity, family, version and metadata.
- Artifact/Endpoint: local weights, remote endpoint or deployment.
- Runtime: software executing a local model or remote API protocol.
- Adapter: translates provider/runtime protocol to DBSARE contracts.
- Capability Profile: validated modalities and operations.
- Credential Reference: pointer to a secret store, never the secret itself.
- Health/Usage: observed status and request telemetry.

## 3. Required capabilities

Text generation, streaming, structured output, tool-call proposal format, vision, audio input/output, embeddings, reranking, classification and multimodal input are independent capabilities. A model is eligible only for capabilities verified by adapter tests and model metadata. Never infer capability from a model name alone.

## 4. Provider/runtime integration

Initial implementation should prioritize:
1. OpenAI-compatible API adapter with explicit compatibility tests.
2. One selected local runtime based on actual hardware and user choice.
3. One cloud provider adapter selected by Owner.
4. Additional adapters only after contract reuse is proven.

Candidate local runtimes include llama.cpp, Ollama, LM Studio, Transformers, vLLM and ONNX Runtime. Candidate cloud APIs include OpenAI, Anthropic, Gemini, Mistral, DeepSeek, OpenRouter and compatible custom endpoints. This list is research scope, not a support promise.

## 5. Component design

| Component | Responsibility |
|---|---|
| Provider Registry | Provider identity, endpoint, status, allowed data classes |
| Model Registry | Model identity, family, version, context and metadata |
| Runtime Registry | Runtime type, version, local process/endpoint, health |
| Adapter Registry | Protocol implementation and compatibility tests |
| Capability Validator | Discover/configure and verify capabilities |
| Credential Resolver | Resolve secret references at request time |
| Inference Gateway | Uniform request/response/stream/cancel contract |
| Usage Collector | Tokens, latency, errors, provider-reported usage |
| Health Manager | Timeouts, rate limits, circuit breaker and degraded state |

## 6. Proposed project structure

```text
dbsare/
  models/
    providers/
    runtimes/
    adapters/
    registry/
    capabilities/
    gateway/
    usage/
    health/
schemas/v1/models/
tests/
  contracts/models/
  adapters/
  integration/providers/
```

## 7. Contract requirements

Every request has request ID, Agent/task identity, model reference, required capabilities, data classification, bounded generation parameters, deadline, cancellation token, and usage attribution. Responses include model/provider/runtime identity, output modality, finish reason, timestamps, usage provenance, warnings, and error classification.

Tool calls are untrusted proposals. They are returned to the application for policy evaluation; the model adapter never executes them.

## 8. Secrets, privacy and cost

Use OS-backed or encrypted credential storage. Logs contain credential references only. Provider routing respects data classification, user opt-in, region/retention settings where applicable, and explicit allowlists. Distinguish provider-reported tokens, estimated usage, invoice-confirmed cost, and Unknown. Never invent pricing or assume free service from a provider label.

## 9. Failure and resource controls

Bound concurrency, queue depth, request size, output tokens, timeouts, retries and local CPU/RAM/VRAM. Support cancellation, circuit breakers, rate-limit backoff, model unload and explicit fallback. Do not transparently replay side-effecting tool actions through a second model.

## 10. Test plan

Run shared adapter contract tests for malformed requests, structured output, streaming order, cancellation, timeout, rate-limit handling, context overflow, missing capabilities, credential failure, usage reporting, provider outages, and privacy routing. Local adapters also require process lifecycle, memory/VRAM ceiling, unload, and crash-recovery tests.

## 11. Exit criteria

- [ ] Provider, model, runtime, adapter and capability entities are separate and versioned.
- [ ] At least one local and one cloud-compatible adapter pass the same contract suite.
- [ ] Capability profiles reflect tested behavior, not marketing claims.
- [ ] Secrets never appear in prompts, logs, source control or Agent-visible configuration.
- [ ] Usage and cost provenance is explicit; unknown remains unknown.
- [ ] Rate limits, timeout, cancellation, retry and fallback are bounded.
- [ ] Data classification and provider allowlists are enforced.
- [ ] Windows/Linux CI validates the supported runtime surface.

## 12. Dependencies and handoff

Depends on Phase 1 contracts and Phase 2 IPC where local runtime supervision requires it. Feeds Phases 7–9 and 11. Does not create Agent identity or grant model-originated tool authority.

## Detailed engineering specification

### 1. Canonical registry entities

**Provider**
- Stable provider ID, provider kind (local, hosted API, gateway/custom endpoint).
- Display name, endpoint identity and allowed regions/locations.
- Authentication method and secret reference (never credential value).
- Supported API/protocol versions, data-classification allowlist and policy state.
- Rate-limit metadata, terms/retention review date, health and lifecycle state.

**Model**
- Stable logical model ID, provider ID, public/model-family name and version.
- Model artifact digest or remote model/deployment reference.
- Context limit and modality metadata with provenance.
- License/usage restrictions, deprecation state and owner-configured tags.
- Capability profile references and last validation time.

**Runtime**
- Stable runtime ID, type and exact version/build.
- Host/platform identity, executable/artifact digest and configuration profile.
- Local endpoint/process identity, resource envelope and health.
- Start/stop/readiness lifecycle and crash/restart policy.

**Adapter**
- Stable adapter ID/version and protocol implementation.
- Provider/runtime compatibility matrix and tested API versions.
- Supported contract features, known deviations and conformance report.
- Timeout/retry/cancellation behavior and safe error mapping.

**Capability Proof**
- Capability name and version.
- State: declared, discovered, tested, unsupported, degraded or expired.
- Evidence source, test suite/version, observed result and timestamp.
- Constraints (modality, context size, structured output, streaming, tool proposal format).
- Expiry/revalidation trigger and adapter/model/runtime versions tested.

A model name or provider marketing page may populate declared metadata but cannot set a capability to tested.

### 2. Inference request/response/stream contracts

**Inference Request**
- Request ID, requesting Agent/task/service identity and correlation IDs.
- Provider/model/runtime/adapter references or routing constraints.
- Required capability set and input modality.
- Messages/content with explicit trust labels and classification.
- Generation parameters with bounded ranges and defaults.
- Output format/schema reference and maximum output size/tokens.
- Deadline, cancellation reference, retry policy and idempotency scope.
- Credential reference resolved only inside the adapter boundary.

**Stream Event**
- Request ID and monotonically increasing sequence number.
- Event kind: started, text/content delta, structured data, tool proposal, usage update, warning, terminal finish or error.
- Payload type, bounded content and timestamp.
- Terminal finish reason; duplicate/out-of-order events are detected.
- Partial output marker and provider/runtime provenance.

**Inference Result**
- Request ID, provider/model/runtime/adapter versions.
- Output content and modality, structured-output validation state.
- Finish reason, start/end timestamps and latency.
- Usage metrics with provenance and missing/unknown indicators.
- Warnings, normalized error and retry/fallback lineage.
- Tool calls represented as proposals only.

### 3. Capability validation lifecycle

1. Provider/model/runtime metadata enters as declared.
2. Registry validates identity, version, endpoint and artifact provenance.
3. Adapter performs bounded discovery where supported.
4. Contract test suite verifies each capability independently.
5. Capability becomes tested only for the exact model/runtime/adapter/version combination tested.
6. Health monitor may mark capability degraded when live behavior diverges.
7. Capability expires when the tested artifact/version changes or validation TTL elapses.
8. Revalidation creates a new proof; prior proof remains auditable.

Capabilities must be granular. A model tested for text streaming is not automatically tested for vision, JSON schema enforcement, audio or tool proposals.

### 4. Adapter conformance requirements

Every adapter must implement the same canonical operations where supported:
- Validate configuration and secret reference.
- Probe health and report readiness/degraded state.
- Submit bounded inference request.
- Stream ordered events with explicit terminal state.
- Cancel request and report cancellation support/limitations.
- Normalize provider errors without leaking credentials.
- Report usage with source/provenance or explicit unknown.
- Expose capability proof and compatibility metadata.
- Apply rate-limit backoff, request timeout and bounded retry.
- Close/release runtime resources cleanly.

Provider-specific features are exposed as declared extensions; they must not silently alter shared semantics.

### 5. Context, streaming and cancellation semantics

- Context accounting includes system/developer/task context, retrieved memory, tool outputs and requested output budget.
- If context exceeds the tested limit, apply a documented deterministic truncation/summarization policy; never silently drop security or provenance metadata.
- Streaming preserves sequence and detects missing/duplicate terminal events.
- Cancellation stops local delivery immediately and propagates to the provider/runtime when supported.
- A provider that cannot cancel may continue billing; report cancellation as locally detached/provider outcome unknown rather than claiming remote cancellation.
- Partial output is retained only under task retention policy and is never marked as a completed response.
- Retries are bounded and only automatic where duplicate request/billing semantics are acceptable; side-effecting tool proposals are never replayed automatically.

### 6. Secrets and provider data governance

- Credential values are resolved only by the adapter/credential boundary at request time.
- Agent configuration and dashboard show credential reference/status, never value.
- Secret rotation invalidates cached credentials according to policy.
- Provider/endpoint allowlist and data classification are checked before serialization/transmission.
- Request logs store identifiers, sizes, timings and normalized errors, not raw sensitive prompts by default.
- Provider region, retention and training/data-use terms are recorded as reviewed metadata with review date; unsupported claims remain unknown.
- Local runtime artifacts are pinned by digest and license/source provenance.

### 7. Failure and recovery matrix

| Failure | Required behavior |
|---|---|
| Invalid provider credentials | Fail request with normalized auth error; never print credential or retry indefinitely. |
| Capability proof expired | Reject routing for that capability until revalidated. |
| Provider rate limit | Respect bounded backoff/deadline; expose rate-limited state. |
| Stream sequence gap | Mark response incomplete/invalid; do not claim success. |
| Cancellation unsupported remotely | Stop local wait/delivery; report remote execution/billing outcome unknown where appropriate. |
| Runtime crash | Mark in-flight request failed/unknown, release or reconcile resource reservation and avoid blind duplicate dispatch. |
| Context overflow | Return explicit overflow or apply approved deterministic truncation policy. |
| Usage missing | Preserve Unknown; do not estimate unless a separate estimate is labelled. |
| Provider policy changes | Suspend endpoint pending review when data handling/region constraints are no longer verified. |

### 8. Phase 6 additional acceptance requirements

- One shared adapter conformance suite runs against local and cloud-compatible adapters.
- Capability proofs are bound to exact model/runtime/adapter versions and expire on material changes.
- Streaming sequence, partial output, cancellation and terminal state are deterministic.
- Every provider request records classification/policy decision and provider/model/endpoint identity.
- Credentials never appear in source control, Agent prompts, logs, traces or ordinary UI/API responses.
- Provider fallback repeats data classification, allowlist, region, capability, budget and policy checks.
- Local runtime startup/unload/crash recovery is bounded on Windows and Linux.

### 9. Owner decisions still open

1. Which local runtime is the first supported runtime for the target hardware and Linux/Windows requirements?
2. Which cloud provider is first, and which data classes may it receive?
3. Is the initial adapter contract OpenAI-compatible only, or should native provider features be represented from the first release?
4. Which model capability test suite and expiry policy are required?
5. Which provider endpoint regions/retention terms are acceptable?
6. Which credential store is approved on Windows and Linux?
