# Phase 2 — Rust/Python Boundary

**Status:** Preparation in progress  
**Depends on:** Phase 1 Shared Foundation — complete and CI-validated  
**Target platforms:** Windows and Linux  
**Languages:** Rust infrastructure + Python Core  
**Execution authority:** `../../plan.md`

## 1. Objective

Establish a narrow, authenticated, bounded local communication boundary between the Rust infrastructure runtime and the Python application Core. This phase implements transport and contract exchange only; it does not add native telemetry, privileged execution, or a general-purpose remote API.

## 2. Required deliverables

- Transport decision with platform-specific implementation details.
- Versioned request, response, event, and error envelopes.
- Explicit peer identity and authentication on both platforms.
- Bounded message framing and payload-size limits.
- Connection/read/write timeouts and deterministic shutdown.
- Backpressure and bounded queues.
- Request IDs, correlation propagation, and idempotency semantics.
- Protocol/schema version negotiation and unsupported-version rejection.
- Rust transport adapter and Python client/server adapter with one authoritative service owner.
- Shared valid/invalid fixtures and cross-platform integration tests.
- Developer diagnostics that do not leak secrets.

## 3. Transport candidates

| Candidate | Windows | Linux | Initial assessment |
|---|---|---|---|
| Named pipes + Unix domain sockets | Native named pipes | Native UDS | Best local-only candidate; different adapters behind one interface |
| TCP loopback | Available | Available | Requires explicit local binding, peer authentication, and port lifecycle; avoid unless required |
| gRPC/Protobuf | Available | Available | Strong ecosystem but adds code-generation/runtime complexity; evaluate against initial payload needs |

The transport decision must evaluate maintenance, Rust/Python support, peer authentication, ACLs, streaming, framing, dependency footprint, and operational complexity. Do not expose a network listener as a side effect of local IPC.

## 4. Security and protocol invariants

- Local IPC is not trusted merely because it is local.
- Authenticate the peer at connection establishment using OS-supported identity/ACL mechanisms.
- The server validates every message, schema version, message type, and payload size.
- Initial maximum frame size: 1 MiB until measured requirements justify another value.
- Apply bounded queues and explicit timeout behavior; no unbounded buffering.
- Correlation IDs are tracing metadata, never credentials.
- Request IDs are unique references; idempotency keys are scoped to operation and caller.
- Unknown message types, malformed envelopes, unsupported versions, and unauthorized callers fail closed.
- No shell command, arbitrary file path, or unrestricted OS action is part of the Phase 2 protocol.
- IPC does not replace the future Rust enforcement broker.

## 5. Implementation sequence

1. Inventory the validated Python/Rust foundation and existing contract fixtures.
2. Threat-model local peer impersonation, unauthorized local clients, replay, oversized frames, partial writes, disconnects, and process crashes.
3. Select transport and record an ADR with platform-specific authentication details.
4. Define protocol envelopes and version-negotiation behavior.
5. Implement Rust transport and Python adapter behind narrow interfaces.
6. Add bounded framing, timeouts, backpressure, and deterministic shutdown.
7. Add shared fixtures and negative tests on Windows and Linux.
8. Integrate one observe-only health/status request-response vertical slice.
9. Validate failure recovery, peer rejection, schema mismatch, and idempotency.
10. Update plan/status and proceed to Phase 3 only after exit evidence is recorded.

## 6. Acceptance criteria

- [ ] Transport and peer-authentication design accepted in an ADR.
- [ ] Windows and Linux adapters enforce local peer authentication.
- [ ] Both languages exchange versioned request/response envelopes.
- [ ] Both languages reject malformed, oversized, unsupported, and unauthorized messages.
- [ ] Correlation and request IDs survive the boundary correctly.
- [ ] Timeouts, disconnects, partial frames, backpressure, and shutdown are tested.
- [ ] Idempotency behavior is explicit and tested.
- [ ] CI covers Python and Rust boundary tests on Windows and Linux.
- [ ] Only observe-only status/health functionality is integrated.
- [ ] No privileged or modifying operation is enabled.

## 7. Out of scope

- Native Windows/Linux telemetry collectors — Phase 3.
- Evidence collection/normalization expansion — Phase 4.
- Rust enforcement broker, approvals, and modifying operations — Phase 5.
- Model registry, Agents, workforce, dashboard, and controlled lab — later phases.
- Remote network API or cloud control plane.
