# ADR-014 — Local IPC Transport

**Status:** Accepted and implemented for the Phase 2 observe-only boundary  
**Date:** 2026-12-25  
**Owner:** ObsiCrypt  
**Scope:** Windows + Linux local Rust/Python communication

## Context

Phase 2 requires a local-only, authenticated, bounded channel between the Python Core and the Rust infrastructure runtime. The channel must not expose a network listener, must preserve the approved hybrid architecture, and must fail closed on malformed or unauthorized messages.

The Rust `interprocess` crate currently provides cross-platform local sockets: Unix domain sockets on Unix and named pipes on Windows. Its listener API exposes Unix socket mode configuration, Windows security-descriptor configuration, and peer credential inspection. See the upstream references below.

## Decision

1. Use **Unix domain sockets on Linux** and **Windows named pipes on Windows**. Do not use TCP loopback for the initial local boundary.
2. Rust owns the listener and the authoritative infrastructure service. Python Core supervises the Rust process and acts as the client.
3. Use the Rust `interprocess` crate, pinned to `=2.4.11`, behind a DBSARE-owned transport adapter. Do not expose crate-specific types to Core contracts.
4. Use a Python transport adapter:
   - Linux: Python standard-library `socket.AF_UNIX`.
   - Windows: a Windows named-pipe client implemented with the Python standard library plus `ctypes` calls to the Windows API, isolated behind the same interface.
5. Use a custom, versioned, length-prefixed UTF-8 JSON protocol:
   - 4-byte unsigned big-endian frame length.
   - Initial maximum frame size: 1 MiB.
   - Reject zero-length, oversized, malformed UTF-8, invalid JSON, unsupported schema versions, and unknown message types.
   - Do not use pickle or automatic object deserialization.
6. Apply OS-level peer access controls:
   - Linux: socket parent directory mode `0700`, socket mode `0600`, and validate peer effective UID using peer credentials.
   - Windows: protected named-pipe DACL limited to the pipe owner and Local System; inspect peer PID for audit/diagnostics, not as a standalone identity proof.
7. Treat the OS user identity as the local trust principal. Same-user processes are within the same OS security principal; if later threat modeling requires process-instance isolation, add a per-launch secret delivered through an inherited private channel rather than command-line arguments or environment variables.
8. Bound connection count, queues, read/write timeouts, and shutdown. The transport must never execute an OS action merely because a message is syntactically valid.

## Rationale

- Local sockets avoid opening a TCP listener and its port-management surface.
- `interprocess` provides a single Rust abstraction while retaining platform-specific access-control hooks.
- The Python adapters remain small and use native local IPC facilities.
- JSON Schema and the existing Error/Audit contracts preserve a readable, versioned boundary.
- A custom byte protocol avoids coupling the Rust runtime to Python object serialization.

## Response drain acknowledgement

Phase 3 adds a `response_ack` control envelope for telemetry snapshot responses only. The Python client sends it after reading and validating the complete frame, reusing the response `message_id` and `correlation_id`. The Rust server holds that one-shot connection open until acknowledgement or a bounded timeout. Health and shutdown responses retain the Phase 2 flow. The Rust writer treats zero-byte writes as transient backpressure and retries until the bounded write deadline. The Windows named-pipe request and response readers, and the telemetry acknowledgement reader, tolerate transient empty reads and stop at their bounded deadlines. Unix stream EOF retains normal disconnect semantics. This is required for reliable larger responses over Windows named pipes; it does not grant authority or trigger a second application operation.

## Consequences

- Phase 2 introduces a small Rust transport dependency and a Windows-only Python adapter dependency.
- The protected DACL is constructed in the Rust listener; Windows CI validates listener creation and owner-client round trips. A separate cross-account denial test is not currently part of the automated runner. Linux CI validates private-directory/socket permissions and peer-UID checks.
- Python and Rust must share frame fixtures and negative tests; a passing unit test in one language is not sufficient.
- IPC is observe-only in Phase 2. The Rust enforcement broker and modifying operations remain Phase 5 work.

## Upstream references

- [interprocess 2.4.11 — ListenerOptions](https://docs.rs/interprocess/2.4.11/interprocess/local_socket/struct.ListenerOptions.html)
- [interprocess 2.4.11 — PeerCreds](https://docs.rs/interprocess/2.4.11/interprocess/local_socket/struct.PeerCreds.html)
- [interprocess 2.4.11 — Unix ListenerOptionsExt](https://docs.rs/interprocess/2.4.11/interprocess/os/unix/local_socket/trait.ListenerOptionsExt.html)
- [interprocess 2.4.11 — Windows SecurityDescriptor](https://docs.rs/interprocess/2.4.11/interprocess/os/windows/security_descriptor/struct.SecurityDescriptor.html)
- [Microsoft — SDDL SID strings](https://learn.microsoft.com/en-us/windows/win32/secauthz/sid-strings)
- [Python — multiprocessing connections](https://docs.python.org/3/library/multiprocessing.html)
