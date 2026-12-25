# Cross-Language Contracts

**Status:** Initial Error and Audit Event v1 contracts implemented; full contract families remain planned.  
**Parent:** ../MASTER_ARCHITECTURE.md

## 1. Purpose

Define stable, versioned interfaces between Rust infrastructure and Python intelligence. Contracts are the boundary; internal structs and Python classes are not cross-language APIs.

## 2. Contract families and implementation status

| Contract family | Current status |
|---|---|
| Error Envelope v1 | Implemented in Python and Rust; shared fixture and schema validation |
| Audit Event v1 | Implemented in Python and Rust; shared fixture and schema validation |
| Health Report v1 | Python process-health producer and JSON Schema validation; Rust producer deferred |
| Telemetry event / evidence reference | Planned for telemetry phases |
| Action proposal / execution request | Planned for security authority phase |
| Permission grant / approval receipt | Planned for security authority phase |
| Task envelope / task result | Planned for IPC and organization phases |
| Model capability / health metadata | Planned for model integration phase |
| Resource metrics | Planned for telemetry and workforce phases |

The selected Rust/Python fixtures live under `tests/fixtures/contracts/`. Rust tests compile the same files with `include_str!`; Python tests parse and compare them.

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

The initial Error and Audit Event v1 fixtures are checked by both language implementations. Broader contract families require matching producer/consumer fixtures and negative tests before being considered implemented.
