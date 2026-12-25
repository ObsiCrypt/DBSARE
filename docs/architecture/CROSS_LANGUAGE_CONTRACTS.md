# Cross-Language Contracts

**Status:** Proposed  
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

Keep transport replaceable. Evaluate:
- gRPC/Protocol Buffers for typed service communication and streaming.
- Unix domain sockets on Linux and named pipes on Windows for local IPC.
- HTTP over loopback only where operational simplicity outweighs overhead and authentication is explicit.
- MessagePack/JSON for selected persisted or diagnostic formats.

Do not select a transport before deployment topology, trust boundary, streaming requirements, and failure semantics are defined. A single application can initially use in-process interfaces for non-sensitive components.

## 4. Contract requirements

Every message defines schema version, identifiers, timestamps, units, required/optional fields, validation, maximum size, sensitivity, compatibility rules, and error behavior.

Requests that can modify state require idempotency keys, explicit scope, expiry, actor identity, and correlation IDs.

## 5. Failure semantics

- Unknown schema version: reject safely.
- Invalid or oversized message: reject and audit.
- Timeout: return bounded failure; do not silently repeat non-idempotent operations.
- Duplicate request: deduplicate using idempotency key.
- Missing identity or approval: deny.
- Transport loss during execution: query operation state; do not blindly replay.

## 6. Security

Authenticate local peers, validate message origin, constrain endpoints, protect secrets, apply size/time limits, and audit authorization decisions. IPC does not itself grant authority.
