# Phase 3 — Owner Decision Proposal

**Status:** Conservative recommendation — not an Owner-ratified decision record  
**Authority:** Root `plan.md`, ADR-014, ADR-015, ADR-016 and the Phase 3 lifecycle/hardening specification.

## Recommended baseline

| ID | Recommended decision | Rationale | What remains open |
|---|---|---|---|
| P3-OD-01 | Keep collection on-demand only in the first accepted release. | Avoids an invented polling cadence and background resource use. | Any future periodic interval, jitter and per-collector schedule. |
| P3-OD-02 | Allow one active snapshot per runtime; reject a concurrent request with a typed busy response; use no waiting queue initially. | Deterministic memory and latency behavior; avoids stale queued snapshots. | Whether a bounded queue is needed after real workload measurements. |
| P3-OD-03 | Require bounded shutdown, bounded restart/backoff, no detached workers and no stale success after restart. | Prevents orphan collection and false evidence. | Numeric shutdown deadline, restart count and backoff values require measurements and Owner acceptance. |
| P3-OD-04 | Measure CPU, memory, latency and recovery on Windows/Linux before setting performance acceptance thresholds. | Hardware/OS differences make arbitrary universal values misleading. | Numeric limits and supported reference hardware classes. |
| P3-OD-05 | Do not add a persistent host identifier to Telemetry Event v1. | Current schema does not define one; hardware-derived identity creates unnecessary privacy and tracking risk. | Whether a future installation-scoped pseudonymous identifier is necessary; any addition requires a versioned schema and privacy review. |
| P3-OD-06 | Test SCM access-denied deterministically through an injected API boundary; optionally add a non-mutating live runner check. | Reliable CI without changing machine-wide service ACLs. | Whether a dedicated privileged/self-hosted runner is required for a separate live denial test. |

## Decision semantics

These recommendations do not silently amend ADR-015, change the Telemetry Event v1 schema or authorize source-code work during the root documentation-only gate.

For each item, the Owner may:
- **Accept** the recommendation as written.
- **Accept with changes** and record the exact replacement.
- **Defer** with an explicit trigger/owner.
- **Reject** and record an alternative with rationale.

A generic approval to continue Phase 3 work is not a numeric performance threshold or an approval to introduce persistent machine identity.

## Phase 3 closure

Even after the decision record is ratified, Phase 3 is not complete until:
1. The P3-SM-001–020 test suite is implemented and executed.
2. Windows/Linux CI evidence is attached to the candidate commit.
3. Resource measurements satisfy Owner-approved thresholds.
4. Existing read-only, privacy and boundedness invariants remain intact.
5. The Owner accepts the resulting evidence and documented residual limitations.

Implementation remains blocked by the root Phases 3–13 preparation gate until that gate is explicitly closed.
