# Phase 2 — Rust/Python Boundary

**Status:** Implemented and CI-validated on Windows + Linux; residual hardening noted below  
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

## 3. Selected transport

ADR-014 selects:

- Linux: Unix domain sockets.
- Windows: named pipes.
- Rust: `interprocess = 2.4.11` listener behind a DBSARE transport adapter.
- Python: standard-library `socket.AF_UNIX` on Linux and a Windows named-pipe client using standard-library `ctypes` calls to the Windows API.
- Rust owns the listener; Python Core supervises the Rust runtime and connects as the client.
- Framing: 4-byte unsigned big-endian length followed by UTF-8 JSON; initial frame limit 1 MiB.
- No TCP listener and no pickle/object deserialization.

The OS-level peer identity is the trust principal: Linux socket mode 0600 plus peer effective UID; Windows protected named-pipe DACL for owner/System. Peer PID is audit metadata, not an authorization credential. The Rust listener installs a protected owner/System DACL. Windows CI validates listener creation, named-pipe round trips, client/server PID binding, and the Core-managed runtime lifecycle. Automated cross-account denial testing remains a hardening follow-up.

See [ADR-014](../architecture/ADR-014-LOCAL-IPC-TRANSPORT.md) and upstream [interprocess ListenerOptions](https://docs.rs/interprocess/2.4.11/interprocess/local_socket/struct.ListenerOptions.html), [PeerCreds](https://docs.rs/interprocess/2.4.11/interprocess/local_socket/struct.PeerCreds.html), [Python multiprocessing connections](https://docs.python.org/3/library/multiprocessing.html), and [Microsoft SDDL SID strings](https://learn.microsoft.com/en-us/windows/win32/secauthz/sid-strings).

## 4. Security and protocol invariants

- Local IPC is not trusted merely because it is local.
- Authenticate the peer at connection establishment using OS-supported identity/ACL mechanisms.
- The server validates every message, schema version, message type, and payload size.
- Initial maximum frame size: 1 MiB until measured requirements justify another value.
- Bound in-flight Python Core requests to one; reject excess concurrent requests immediately. The Rust server processes one request at a time. Frame sizes and read/write/accept waits are bounded.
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

- [x] Transport and peer-authentication design accepted in ADR-014.
- [x] Windows named-pipe and Linux UDS adapters implemented.
- [x] Rust listener applies OS-level access controls; Linux validates peer effective UID and Windows uses a protected owner/System DACL.
- [x] Python client validates the expected Rust server PID; Windows and Linux runtime round trips pass.
- [x] Both languages exchange the versioned JSON envelope v1; unsupported schema versions and unknown message types are rejected.
- [x] Four-byte big-endian framing and the 1 MiB frame limit are enforced in both languages.
- [x] Malformed JSON, invalid identifiers, unknown fields/types, invalid payloads, zero/oversized frames, and truncated frames have negative tests.
- [x] Accept/read/write waits are bounded; timeout and partial-frame behavior is tested.
- [x] Core request concurrency is bounded to one in-flight request; excess requests are rejected immediately and tested.
- [x] Rust idempotency cache is bounded, TTL-based, and rejects message-ID reuse with a different request.
- [x] Correlation and request IDs are checked across request/response boundaries.
- [x] Rust runtime startup, readiness, health request, graceful shutdown, and bounded termination fallback are integrated with Core lifecycle.
- [x] CI validates Rust and Python protocol/runtime behavior on Windows and Linux; latest head is db901227a9ea7ad8cd5e1eb34dc5d7b6545e71a9.
- [x] Only observe-only health/status and shutdown lifecycle messages are supported; no privileged operation is enabled.

**Validation runs on the latest branch head:**
- Python Push: [51837830114](https://github.com/ObsiCrypt/DBSARE/actions/runs/51837830114) and Pull Request: [51840515538](https://github.com/ObsiCrypt/DBSARE/actions/runs/51840515538).
- Rust Push: [51837830106](https://github.com/ObsiCrypt/DBSARE/actions/runs/51837830106) and Pull Request: [51840515503](https://github.com/ObsiCrypt/DBSARE/actions/runs/51840515503).
- Rust–Python IPC Push: [51837830135](https://github.com/ObsiCrypt/DBSARE/actions/runs/51837830135).

**Residual hardening:** Automated Windows cross-account DACL-denial testing, process-instance authentication beyond the OS-user trust principal, protocol negotiation for future multi-version peers, and load/latency benchmarks remain out of scope for Phase 2 acceptance. These must be addressed before the IPC boundary is used for privileged operations or exposed beyond the local service trust boundary.

## 7. Out of scope

- Native Windows/Linux telemetry collectors — Phase 3.
- Evidence collection/normalization expansion — Phase 4.
- Rust enforcement broker, approvals, and modifying operations — Phase 5.
- Model registry, Agents, workforce, dashboard, and controlled lab — later phases.
- Remote network API or cloud control plane.
