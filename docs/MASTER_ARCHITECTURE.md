# DBSARE Master Architecture

**Status:** Approved target architecture — Owner approval recorded 2026-12-25  
**Authority:** Master architectural reference for the DBSARE repository  
**Execution plan:** ../plan.md  
**Project:** DeepBlackStone Adaptive Reasoning Engine

## 1. Product identity

DBSARE is an evidence-grounded AI Cyber Defense Engineer designed for authorized and controlled environments. It combines platform telemetry, evidence management, environment modeling, knowledge, reasoning, investigation, policy-controlled defensive actions, verification, and reporting.

DBSARE is not a chatbot with security tools attached, a scanner or SIEM replacement by definition, an unrestricted autonomous shell agent, an LLM wrapper, or a collection of agents with unbounded permissions.

Its intelligence is replaceable; its security, evidence, state, and governance are system-owned.

## 2. Source of truth and current repository baseline

GitHub repository ObsiCrypt/DBSARE is the sole source of truth for project state. Do not use an external local directory as a competing status authority.

The current repository contains the Python application foundation and a Rust workspace. Phase 1 implements shared Rust/Python primitives and contracts; Phase 2 adds a CI-validated Rust-owned local IPC runtime for Linux UDS and Windows named pipes, with Python client adapters and Core lifecycle supervision. These are validated foundation slices, not production-complete telemetry, model, Agent, dashboard, or enforcement systems.

This document defines the Owner-approved target architecture. Approval establishes the design baseline; it does not mean the architecture has been implemented. Implementation and validation claims require code and reproducible tests in this repository.

## 3. System context

~~~mermaid
flowchart TB
  OWNER["Owner / User"] --> UI["GUI / CLI / Voice"]
  UI --> APP["Python DBSARE Application Core"]
  APP --> ORG["Organization & Agent Runtime"]
  APP --> CYBER["Cyber Defense Intelligence"]
  APP --> MODELS["Universal Model Management"]
  CYBER --> EVIDENCE["Evidence & Environment"]
  EVIDENCE --> BRAIN["Brain / Knowledge Graph"]
  CYBER --> REASON["Reasoning & Investigation"]
  ORG --> MODELS
  APP --> POLICY["Policy Request / Authorization API"]
  POLICY --> GATE["Rust Enforcement & Execution Broker"]
  GATE --> OS["Windows / Linux"]
  OS --> TELEMETRY["Rust / Native Telemetry Adapters"]
  TELEMETRY --> EVIDENCE
  APP --> AUDIT["Audit / Observability"]
  GATE --> AUDIT
~~~

The diagram expresses logical responsibilities, not a mandatory process topology. Components may initially share a process. Service separation requires a security, platform, performance, or reliability justification.

## 4. Architectural layers

### 4.1 Interaction layer
GUI, CLI, and Voice are interfaces to the same application APIs. They do not own reasoning, permissions, or separate system state. UI actions pass through the same authorization model as programmatic requests.

### 4.2 Python application and intelligence layer
Owns workflow orchestration, agents, model selection, reasoning, investigation, Brain/Memory logic, reporting, analytics, and dashboard backend. Python is selected for its AI/ML ecosystem and development velocity.

### 4.3 Rust system and enforcement layer
Owns native platform integration and components where throughput, latency, resource efficiency, memory safety, process isolation, or a hard security boundary justify Rust. The repository currently implements the shared foundation and the Phase 2 local IPC runtime with Core-managed process supervision. Native telemetry adapters and the final execution enforcement broker remain future phases.

### 4.4 Shared contract layer
Versioned schemas define events, evidence, actions, permission requests, task envelopes, model capabilities, usage, audit records, and service health. Rust and Python must not share implicit assumptions or unversioned private data structures.

### 4.5 Persistence layer
Storage technology remains behind interfaces. Evidence, audit, Brain, Memory, organization state, model configuration, and runtime sessions have distinct lifecycles and access policies. SQLite remains a valid initial foundation; graph/database replacement is an open decision driven by measured needs.

## 5. Rust/Python responsibility boundary

| Domain | Authoritative owner | Notes |
|---|---|---|
| Native OS telemetry | Rust/platform adapter | Python may prototype or use a stable library when performance is adequate |
| High-rate event pipeline | Rust where benchmarked | Backpressure and bounded queues required |
| Event semantics and workflows | Python | Contract-defined normalized events |
| Evidence lifecycle | Python orchestration + Rust integrity primitives | One canonical evidence schema |
| Brain/Memory | Python | Storage abstraction; no duplicate Rust graph implementation |
| Reasoning/investigation | Python | Models assist but do not own state transitions |
| Agents/organization | Python | Role identity separate from model |
| Model/provider adapters | Python | Adapter per API/runtime family |
| Hardware/resource monitoring | Rust collectors + Python scheduler | Rust observes; Python schedules |
| Policy authoring/workflow | Python interfaces | Policy semantics are explicit and versioned |
| Final authorization/enforcement | Rust broker | Fail closed; cannot be bypassed by model output |
| OS action execution | Rust broker/platform adapters | Allowlisted, scoped, audited operations |
| Dashboard/API | Python initially | Frontend technology remains open |
| Audit | Shared contract; durable append-oriented store | Both layers emit correlated records |

A subsystem has one authoritative owner. Cross-language calls use contracts. Rust is not a blanket rewrite target.

## 6. Core cybersecurity lifecycle

~~~text
Observe
 → Collect
 → Preserve Raw Evidence
 → Parse / Normalize
 → Validate Provenance
 → Correlate
 → Update Environment Model / Brain
 → Reason with Explicit Uncertainty
 → Investigate
 → Recommend
 → Propose an Action
 → Policy Evaluation
 → Owner Approval when required
 → Rust Enforcement
 → Execute within Scope
 → Verify
 → Audit
 → Retain Validated Outcome
 → Report
~~~

Evidence is not a conclusion. A model-generated interpretation is not a fact. A recommendation is not authorization.

## 7. Evidence, Brain, Memory, and Environment

- **Evidence:** observations with source, time, raw reference, transformations, integrity metadata, sensitivity, and provenance.
- **Environment Model:** current and historical observed state of hosts, services, users, processes, network relationships, and assets.
- **Brain:** knowledge representation of cybersecurity entities and relationships; supports graph queries and deterministic traversal.
- **Memory:** retained context, validated outcomes, investigation history, and operational context.
- **Audit:** append-oriented record of decisions, approvals, access, execution, verification, and failures.

These are related but not interchangeable. Do not store raw evidence as agent memory or treat memory as authoritative evidence.

## 8. Organization and AI workforce

The Owner is the ultimate authority. CEO is an executive Agent that coordinates work but is not a security authority and is not a mandatory gateway for every interaction.

Employee Agents have stable identities, roles, responsibilities, skills, model assignments, tools, permissions, context scopes, and audit identities. Owner can communicate directly with any active employee. Agents can execute within bounded authority, ask peers, consult CEO, escalate, request approval, or refuse tasks outside scope.

Role descriptions are human-readable Markdown. Structured configuration defines capabilities and requested permissions. The Policy/Enforcement system validates actual grants; an Agent file cannot grant privileges.

CEO and employee roles are stable independently of model choice. Replacing a model must not alter identity, permissions, or responsibilities.

### Operating modes
- **Single-Model:** one model is assigned to CEO; CEO performs all supported functions through task-specific workflows. Specialized employee definitions may remain dormant; do not simulate independent models.
- **Multi-Model:** multiple agents use dedicated or shared models.
- **Hybrid:** CEO coordinates selected specialized agents and shared model pools.

## 9. Universal model integration

Separate Provider, Model, Runtime, Adapter, Capability, and Assignment concepts.

~~~text
Provider → Model Artifact/API → Runtime/Adapter → Capability Profile → Model Group → Agent/Task
~~~

Support targets include local runtimes such as Ollama, llama.cpp, LM Studio, Transformers, vLLM, ONNX Runtime, and cloud APIs such as OpenAI, Anthropic, Gemini, Mistral, DeepSeek, OpenRouter, and compatible custom endpoints.

Model families include LLM, VLM, multimodal, embeddings, rerankers, classifiers, anomaly detectors, audio, and domain-specific models.

Do not promise every model can run automatically. Compatibility requires a supported artifact format, runtime, adapter, dependencies, license/terms, hardware, and capability validation.

Model groups support primary, fallback, task suitability, priority, budgets, concurrency, and resource constraints. A model may be shared by multiple agents subject to scheduling and isolation.

## 10. Model routing and observability

Routing considers task type, required capabilities, model availability, context length, structured output/tool support, latency, quality targets, provider rate limits, cost, budget, local CPU/RAM/GPU/VRAM capacity, queue depth, concurrency, and data sensitivity.

Track provider-reported token usage separately from estimates and invoices. Track local inference time and resource use separately from cloud billing. Unknown values must remain unknown, not fabricated.

## 11. Security and trust model

The security authority is independent of all Agents and Models.

1. Agent creates a structured Action Proposal.
2. Python validates workflow and submits a request.
3. Rust enforcement broker validates identity, scoped grants, allowlists, target, operation, resource limits, expiry, and approval evidence.
4. Sensitive actions pause for Owner approval.
5. Rust executes only the authorized operation.
6. Results are validated and verified.
7. Audit records are persisted.

The broker fails closed when policy, identity, scope, or approval cannot be verified. There is no unrestricted shell endpoint. External telemetry and tool output are untrusted data and must not become instructions.

## 12. Multi-platform architecture

Windows and Linux use native adapters that emit shared normalized contracts. The shared application layer should not depend on platform-specific event formats.

Platform-specific responsibilities include process/service inspection, event sources, filesystem events, network metadata, privilege model, service lifecycle, and installer behavior. Capabilities differ by platform; unsupported features must be reported explicitly rather than pretending parity.

## 13. Dashboard

The dashboard is a management and observability surface, not a privileged execution shortcut. It includes:
- System Overview.
- Organization, Departments, Employees, CEO.
- Agent conversations and task delegation.
- Providers, Models, Runtimes, Capabilities.
- Model Groups and Assignments.
- Tools, Permissions, Approvals.
- Telemetry, Evidence, Brain, Investigations.
- Tasks, Execution, Verification, Audit.
- Usage, Performance, Budgets, Cost.
- Platform health and resource utilization.

## 14. Deployment and hardware strategy

Support minimal installations and optional capabilities. Local model inference is optional and constrained by hardware. Resource-aware scheduling, lazy loading, bounded concurrency, model unloading, queueing, and cloud fallback are design requirements. The architecture must work with one model and with no local GPU.

## 15. Quality attributes

- Security: deny-by-default, least privilege, isolation, auditability.
- Reliability: bounded queues, timeouts, retries with idempotency, health checks.
- Portability: Windows/Linux adapters with shared contracts.
- Modularity: replaceable providers, models, runtimes, and storage backends.
- Performance: benchmark-driven Rust adoption.
- Explainability: evidence provenance, confidence, and auditable rationale.
- Maintainability: typed contracts, tests, documentation-first changes.
- Resource efficiency: bounded CPU/RAM/VRAM and graceful degradation.

## 16. Open decisions

See architecture/DECISION_REGISTER.md. The initial local IPC transport is decided by ADR-014. Remaining decisions include persistence technology, GUI framework, sandboxing, department roster, provider priorities, and future multi-version IPC negotiation; do not silently finalize them without evidence and an ADR.
