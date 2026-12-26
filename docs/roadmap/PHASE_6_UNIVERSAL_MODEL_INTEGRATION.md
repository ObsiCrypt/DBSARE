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
