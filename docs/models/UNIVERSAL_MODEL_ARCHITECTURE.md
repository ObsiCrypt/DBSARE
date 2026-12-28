# Universal Model Integration Architecture

**Status:** Approved target architecture; implementation planned  
**Parent:** ../MASTER_ARCHITECTURE.md

## 1. Objective

Integrate supported local and cloud AI models through replaceable adapters without coupling DBSARE Core or Agent identity to a provider.

## 2. Separate concepts

- **Provider:** service/vendor or local model host.
- **Model:** logical model identifier and version.
- **Artifact:** local weights or remote model endpoint.
- **Runtime:** software that executes the model.
- **Adapter:** protocol and capability translation into DBSARE contracts.
- **Capability profile:** verified input/output modalities and supported operations.
- **Assignment:** link between an Agent/task class and a model or group.
- **Group:** eligible model pool with routing and fallback policy.

## 3. Model families

LLM, VLM, multimodal, embedding, reranker, classifier, anomaly detection, malware/domain-specific ML, speech recognition, speech synthesis, and other specialized inference models.

Not every model supports every feature. Tool calling, JSON output, vision, audio, streaming, context length, and embedding dimensions must be discovered or explicitly configured and validated.

## 4. Integration targets

Potential local adapters: Ollama, llama.cpp, LM Studio, Hugging Face Transformers, vLLM, ONNX Runtime, and custom Python runtimes.

Potential cloud adapters: OpenAI, Anthropic, Gemini, Mistral, DeepSeek, OpenRouter, Groq, Together, Fireworks, Cohere, Azure AI, AWS Bedrock, and custom compatible APIs.

This is a target compatibility list, not a claim that every model/format/runtime is currently supported. Compatibility depends on adapter, runtime, model format, dependency versions, license/terms, hardware, and provider API.

## 5. Model groups and routing

A group may define primary and fallback models, allowed task types, capability requirements, priority, concurrency, context constraints, privacy class, budget, and resource ceiling.

Routing evaluates task capability, model health, latency, quality target, token budget, provider rate limits, data sensitivity, local hardware, queue depth, and fallback policy. User-defined rules take precedence over automatic selection within the configured allowlist.

## 6. Assignment modes

- Manual: Owner selects exact model.
- Group: Owner assigns an eligible model group.
- Automatic: router selects within explicit constraints.
- Hybrid: Owner defines constraints and priorities; router selects a candidate.

A model can be shared by multiple Agents. A scheduler must enforce concurrency and prevent local resource overcommit.

## 7. Usage and cost

Track request ID, Agent, task, provider, model, runtime, input/output/cached tokens where available, latency, error, local resource usage, and source of usage data.

Distinguish provider-reported usage, estimated cost, and invoice-confirmed cost. Missing data remains Unknown. Local models have no provider token invoice by default; track inference and hardware resource metrics separately.

## 8. Secrets and privacy

API keys are stored in an encrypted secret store or OS-backed credential facility. Never commit keys, print them in logs, or expose them to Agents that do not need them. Apply provider-specific data classification and consent rules.

## 9. Failure handling

Support health checks, timeouts, bounded retries, rate-limit handling, circuit breakers, fallback, cancellation, and explicit degraded states. Do not retry non-idempotent tool actions through model fallback.
