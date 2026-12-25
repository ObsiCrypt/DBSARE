# Multi-Platform Architecture: Windows and Linux

**Status:** Approved target architecture; implementation planned  
**Parent:** ../MASTER_ARCHITECTURE.md

## 1. Goal

Support Windows and Linux as first-class target platforms while keeping a shared evidence, reasoning, investigation, and organization model.

## 2. Layering

1. Platform-native collectors and service adapters.
2. Normalization into versioned platform-neutral event contracts.
3. Shared evidence pipeline with provenance.
4. Shared Environment Model, Brain, Memory, reasoning, and investigation.
5. Platform-specific action adapters behind the same authorization boundary.

## 3. Windows adapter scope

Potential sources include Windows Event Log, process and service metadata, network connection metadata, filesystem metadata/events, scheduled tasks, and host configuration. Use documented APIs and explicit privileges. Unsupported or unavailable sources must be represented in capability status.

## 4. Linux adapter scope

Potential sources include journald, procfs, process/service metadata, filesystem metadata/events, network connection metadata, and host configuration. Distribution-specific differences must be isolated in adapters.

## 5. Unified event envelope

Every normalized event should include schema version and stable event ID; event type and source platform; host/asset identity; observed and ingested timestamps; collector identity and version; raw evidence reference and integrity metadata; normalized attributes; provenance and confidence where applicable; sensitivity and retention classification.

## 6. Capability discovery

At startup, each platform adapter reports supported collectors, required privileges, health, version, and limitations. The dashboard distinguishes unavailable, unsupported, disabled, permission-denied, and unhealthy states.

## 7. Cross-platform parity

Parity means equivalent security meaning and usable evidence contracts, not identical low-level APIs. Test each adapter on its native OS and run shared contract tests on both platforms.

## 8. Safety

Start with read-only collection. Modifying operations remain disabled unless policy and Rust enforcement explicitly authorize them.
