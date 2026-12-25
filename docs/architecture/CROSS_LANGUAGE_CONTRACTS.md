# Cross-Language Contracts

**Status:** Approved contract architecture; concrete schemas and tests planned  
**Parent:** ../MASTER_ARCHITECTURE.md

## 1. Purpose

Define stable, versioned interfaces between Rust infrastructure and Python intelligence. Contracts are the boundary; internal structs and Python classes are not cross-language APIs.

## 2. Contract families

- Telemetry event envelope.
- Evidence record and evidence reference.
- Action proposal and execution request.
- Permission grant and approval receipt.
- Task envelope and task result.
- Model capability and health metadata.
- Resource metrics.
- Audit event.
- Service health and error response.

## 3. Transport selection

Keep transport replaceable. Evaluate gRPC/Protocol Buffers, JSON over authenticated local IPC, and other bounded transports against deployment topology, streaming needs, trust boundaries, versioning, observability, and operational complexity. Do not select IPC solely by familiarity.

## 4. Contract requirements

Every contract must define schema version, stable identifiers, required and optional fields, validation rules, timestamps, provenance, sensitivity, compatibility behavior, failure semantics, and test fixtures.

## 5. Security requirements

- Authenticate local peers where a process boundary exists.
- Validate every message at both producer and consumer boundaries.
- Apply message-size and queue limits.
- Reject unknown privileged operations and unsupported schema versions.
- Treat all payload text as untrusted data.
- Do not place secrets in ordinary event or action envelopes.
- Bind action approvals to actor, operation, target, scope, and expiry.
- Rust remains the final authority for privileged execution.

## 6. Compatibility

Use explicit additive evolution where possible. Breaking changes require a new major schema version and a documented migration plan. Unknown fields may be ignored only where the contract explicitly permits it; authorization fields must never be silently ignored.

## 7. Validation

Contract fixtures and negative tests must be shared across Rust and Python. A contract is not implemented or validated merely because a conceptual schema is documented.
