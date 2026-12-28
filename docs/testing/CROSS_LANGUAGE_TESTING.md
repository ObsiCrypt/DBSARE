# Cross-Language and System Testing Strategy

**Status:** Proposed

## 1. Test layers

- Rust unit and platform adapter tests.
- Python unit and workflow tests.
- Schema and serialization tests.
- Rust/Python contract compatibility tests.
- IPC authentication and failure tests.
- Integration tests across evidence, reasoning, policy, and agents.
- Security tests for authorization, delegation, prompt injection, and isolation.
- Windows-native and Linux-native adapter tests.
- End-to-end controlled-lab tests.
- Performance and resource benchmarks.

## 2. Required negative tests

- Unknown schema version.
- Missing/invalid identity.
- Expired or out-of-scope permission.
- Missing approval.
- Malformed or oversized message.
- IPC timeout or peer disconnect.
- Duplicate request and idempotency handling.
- Queue saturation and resource exhaustion.
- Prompt injection embedded in logs/tool output.
- Evidence corruption or provenance mismatch.
- Model unavailable, rate limited, or returning invalid structured output.
- Fallback model lacks required capability.

## 3. Performance gates

Record baseline and candidate results for throughput, p50/p95 latency, CPU, memory, queue depth, and error rate. Rust migration is accepted only when it improves a relevant measured quality without unacceptable complexity or regression.

## 4. Test evidence

Each phase records exact commands, environment, commit SHA, test results, known limitations, and reviewer decision. A green unit suite alone does not prove production readiness.
