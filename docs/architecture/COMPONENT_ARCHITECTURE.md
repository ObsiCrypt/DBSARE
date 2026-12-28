# Component Architecture

**Canonical target architecture:** ../MASTER_ARCHITECTURE.md  
**Status:** Proposed target; component presence in the repository does not imply production completeness.

| Component | Primary language/owner | Responsibility | Must not own |
|---|---|---|---|
| Interaction Layer | Python/API + frontend | GUI, CLI, Voice | Authorization or core state |
| Application Core | Python | Lifecycle and orchestration | Unrestricted execution |
| Organization Engine | Python | Owner-facing org model, CEO, employees, departments | Permission enforcement |
| Agent Runtime | Python | Agent identity, context, task lifecycle | Privilege escalation |
| Model Manager | Python | Providers, models, runtimes, capabilities, groups, routing | Security authority |
| Reasoning Engine | Python | Evidence-grounded analysis and hypotheses | Authorization |
| Investigation Engine | Python | Stateful investigations and plans | Unbounded autonomy |
| Brain | Python | Cyber entities and relationships | Raw transient context only |
| Memory | Python | Retained context/history/outcomes | Evidence authority or authorization |
| Environment Model | Python | Observed current/historical environment state | UI |
| Evidence Layer | Python lifecycle + Rust integrity primitives | Collection contracts, provenance, integrity | Final conclusions |
| Telemetry Adapters | Rust/native where justified | Windows/Linux observations | Agent reasoning |
| Event Pipeline | Rust where benchmarked | Ingestion, buffering, filtering, backpressure | Business workflow |
| Policy Workflow | Python | Build and evaluate policy requests | Final privileged execution |
| Enforcement Broker | Rust | Final permission checks and bounded execution | Model decisions |
| Resource Manager | Rust metrics + Python scheduler | Hardware metrics and workload admission | Model identity |
| Audit | Shared schema, durable store | Decisions, access, approvals, execution | Secrets or private chain-of-thought |

## Ownership rule

Every state transition and authoritative subsystem has one owner. Cross-language interactions use versioned contracts. Rust and Python may cooperate, but must not maintain competing copies of the same policy, evidence, Brain, Memory, or Agent state.

## Migration rule

Keep existing Python foundations until an extracted Rust implementation passes contract, parity, security, and performance tests. Rust adoption is benchmark-driven, not a blanket rewrite.
