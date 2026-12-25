# Rust / Python Responsibility Boundaries

**Status:** Approved architecture; Phase 1 Rust foundation implemented, remaining native components planned  
**Parent:** ../MASTER_ARCHITECTURE.md

## 1. Decision principle

Use Rust when native OS integration, measured throughput, predictable latency, memory safety, resource control, process isolation, or a security enforcement boundary provides a concrete benefit. Use Python for AI/ML, orchestration, data science, model integration, and application logic.

Do not choose a language based on prestige or assumed speed. Benchmark representative workloads. Do not rewrite stable Python components without parity tests and a demonstrated need.

## 2. Rust responsibilities

- Windows and Linux native telemetry adapters.
- High-volume event ingestion, filtering, buffering, and bounded queues.
- Native process, service, filesystem, and network metadata collection.
- Resource and worker supervision.
- High-throughput evidence integrity operations where measured.
- Privileged execution broker and final authorization enforcement.
- Platform service lifecycle and narrow native helpers.

## 3. Python responsibilities

- Core application orchestration.
- Organization, CEO, Employee Agents, delegation, and task workflows.
- Model/provider/runtime adapters and model routing.
- Brain, Memory, reasoning, correlation, investigation, and cybersecurity analysis.
- Threat-intelligence integrations and ML workflows.
- Dashboard backend, reporting, analytics, and evaluation.

## 4. Shared responsibilities and ownership

| Concern | Owner | Supporting side |
|---|---|---|
| Event schema | Shared contract | Rust emits; Python consumes |
| Evidence schema | Python semantic lifecycle | Rust may provide integrity primitives |
| Authorization | Rust final enforcement | Python requests and presents policy context |
| Resource metrics | Rust/platform collectors | Python scheduler consumes metrics |
| Model usage | Python model adapter | Rust runtime monitor may add local process metrics |
| Audit | Shared schema | Both emit; one durable audit service/store |

There must be one authoritative owner for each state transition.

## 5. Migration strategy

1. Keep the existing Python foundation intact.
2. Define contract and tests before extracting a subsystem.
3. Select one narrow, measurable workload.
4. Implement the Rust component behind the same contract.
5. Run differential and integration tests against the Python/reference behavior.
6. Benchmark throughput, latency, CPU, memory, and operational complexity.
7. Switch the default only after parity and acceptance criteria pass.
8. Retain a rollback path until the Rust implementation is validated.

## 6. Anti-patterns

- Rewriting all Python code in Rust.
- Calling Python from Rust or Rust from Python for every tiny operation.
- Duplicating Brain, Memory, policy state, or model routing in both languages.
- Treating Rust as automatically secure without threat modeling.
- Exposing a generic shell or arbitrary command execution API.
- Creating a microservice for every module before deployment needs justify it.

## 7. Initial Rust candidates

Priority candidates are read-only telemetry adapters, event ingestion/buffering, resource monitoring, and the final execution broker. Exact extraction order follows the threat model, contract readiness, and benchmarks.
