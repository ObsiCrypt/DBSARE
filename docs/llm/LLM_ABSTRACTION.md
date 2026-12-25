# Model Abstraction

**Canonical target architecture:** ../MASTER_ARCHITECTURE.md  
**Status:** Existing LLM abstraction foundation; universal model integration is proposed.

## Principle

Qwen3 or another model is a replaceable backend, not DBSARE itself. Core workflows must remain valid if a model provider is changed or temporarily unavailable.

## Expand from LLM backend to universal model integration

The model layer should distinguish:
- Provider.
- Model and version.
- Local artifact or remote endpoint.
- Runtime.
- Adapter.
- Capability profile.
- Model group.
- Agent/task assignment.
- Usage and health.

Model families include LLM, VLM, multimodal, embedding, reranking, classification, anomaly detection, audio, and specialized ML models.

## Interface responsibilities

- Model invocation and structured request/response.
- Capability discovery and validation.
- Context assembly and token/resource limits.
- Streaming, cancellation, timeout, and error handling.
- Health, rate limits, and fallback.
- Usage, latency, and cost provenance.
- Provider-specific data handling.

## Compatibility rule

A model is supported only when its artifact/API, runtime, adapter, dependencies, hardware, and required capabilities are validated. Do not claim universal compatibility from a model name or file format alone.

## Research separation

DBSARE_AI_PFE mechanistic-interpretability research remains separate from the production model registry and runtime.
