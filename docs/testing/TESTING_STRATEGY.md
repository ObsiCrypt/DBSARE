# Testing Strategy

**Canonical expanded strategy:** CROSS_LANGUAGE_TESTING.md

## Test layers

1. Python unit tests.
2. Rust unit and platform adapter tests.
3. Contract/schema tests.
4. Cross-language serialization and IPC tests.
5. Evidence parser and provenance tests.
6. Integration tests.
7. Security/policy tests.
8. Investigation lifecycle tests.
9. Windows-native and Linux-native tests.
10. End-to-end controlled-lab tests.
11. Regression tests.
12. Performance and resource benchmarks.

## Security-specific testing

Test prompt injection in observed data, malformed tool output, permission bypass attempts, invalid action proposals, expired grants, missing approvals, delegated privilege escalation, evidence corruption, IPC spoofing, oversized messages, resource exhaustion, and failure recovery.

## Rust migration testing

A Rust replacement must pass contract and parity tests against the current behavior, then demonstrate a measured improvement in relevant throughput, latency, CPU, memory, or security isolation without unacceptable complexity.

## Rule

A test validates an explicit contract or behavior. Passing tests do not replace architectural review. A phase is not complete without reproducible evidence recorded against a repository commit.
