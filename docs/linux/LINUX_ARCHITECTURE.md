# Linux Platform Adapter Architecture

**Status:** Platform-specific companion to the Windows + Linux target architecture.  
**Canonical architecture:** ../architecture/MULTI_PLATFORM_ARCHITECTURE.md

DBSARE is no longer specified as Linux-only. Linux is one first-class target platform alongside Windows.

## Linux-specific responsibilities

- Discover distribution, kernel, and runtime capabilities.
- Collect approved read-only host and process metadata.
- Integrate journald and procfs where available.
- Collect service, filesystem, and network metadata through documented interfaces.
- Report required privileges and unavailable capabilities.
- Emit versioned, platform-neutral event contracts.
- Support safe service lifecycle, health checks, and resource monitoring.

## Boundaries

Linux-specific APIs remain inside the Linux adapter. Shared Python intelligence, evidence, Brain, Memory, reasoning, investigation, and organization logic consume normalized contracts.

Read-only collection is the initial implementation scope. Any modifying operation requires explicit policy authorization and the enforcement broker.

## Status

This document describes target requirements. It does not claim that the Linux adapter is fully implemented.
