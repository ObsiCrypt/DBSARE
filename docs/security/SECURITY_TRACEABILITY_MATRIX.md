# Security Traceability Matrix — Phases 3–13

**Status:** Initial threat/control/verification baseline — detailed threat modelling remains open  
**Authority:** Security Architecture, Agent Security Model, accepted ADRs, Phase 5 plan  
**Rule:** A documented control is not an implemented control. Verification status must be based on reproducible test evidence.

## 1. Security invariants

- Owner is the ultimate authority; CEO and employee Agents are not security authorities.
- Deny by default; least privilege; scoped, expiring grants.
- Agent identity is independent of model/provider selection.
- Model output, imported files, telemetry, intelligence and tool results are untrusted data.
- Sensitive operations pass the Phase 5 policy service and Rust-owned final enforcement broker.
- UI, Python Core, Agent prompts and model adapters cannot bypass Rust enforcement.
- Secrets are isolated from logs, evidence, prompts, ordinary API reads and exports.
- Every sensitive decision/action is correlated with auditable evidence.
- Windows and Linux are first-class security targets.
- Lab targets are owned/authorized and isolated; no third-party production target is in scope.

## 2. Threat/control/verification matrix

| ID | Threat / abuse case | Affected boundary | Required control | Owner phase | Planned verification |
|---|---|---|---|---:|---|
| SEC-001 | Malformed or oversized telemetry exhausts parser/memory | OS collector → IPC → ingestion | Bounded buffers, strict schema validation, payload/count/depth/time limits, reject/quarantine invalid records | 3 | Fuzz schema parsers; boundary-size tests; malformed-frame tests; memory/time budget tests on Windows/Linux |
| SEC-002 | Permission denial or collector failure is misreported as absence | OS APIs → telemetry event | Explicit capability/error/truncation/timeout state; never synthesize empty success | 3 | Denied-access fixtures and deterministic platform integration tests |
| SEC-003 | Local IPC peer spoofing or unauthorized process connection | Python ↔ Rust IPC | OS-authenticated peer identity, restrictive ACL/DACL, endpoint permissions, process/service identity binding | 2/5 | Cross-user denial, unauthorized process, endpoint ACL and peer-identity tests |
| SEC-004 | Replay, duplicate or out-of-order IPC messages | IPC boundary | Request IDs, idempotency, bounded replay protection, protocol versioning and explicit ordering semantics | 2/5 | Duplicate/replay/reorder and restart recovery tests |
| SEC-005 | Evidence tampering or substitution | Evidence storage/export | Canonical digest, integrity verification on write/read/export, provenance chain, quarantine on mismatch | 4 | Tamper-after-write/read/export tests; digest canonicalization fixtures |
| SEC-006 | Malicious imported evidence or intelligence prompt injection | File/import/provider → Core/Agent | Treat content as untrusted data; separate instructions from content; bounded parser; source attribution; no automatic tool execution | 4/6/10 | Adversarial fixtures with embedded instructions, malformed content and malicious metadata |
| SEC-007 | Caller forges actor identity or permission claims | Core/API/IPC → Policy | Authenticate service/peer identity independently; derive grants from trusted policy store, not request fields | 5 | Spoofed actor, forged scope, cross-account and compromised-client tests |
| SEC-008 | Approval receipt reused for changed target/parameters | Approval service → Rust broker | Canonical exact-action binding, expiry, nonce/replay control, policy-version binding, authenticated approver | 5 | Mutated parameter/target/actor/policy and replay tests |
| SEC-009 | Python/Core/Agent bypasses privileged-action broker | Agent/Core/UI → OS | Rust broker is final enforcement boundary; OS capabilities and IPC ACL prevent direct privileged path | 5 | Static architecture review plus negative integration tests for direct-path attempts |
| SEC-010 | Arbitrary shell or unbounded operation execution | Broker → OS | Typed allowlisted operations, strict parameter schemas, bounded duration/output/resources, no generic shell escape hatch | 5 | Unknown operation, argument injection, path traversal, timeout and output-cap tests |
| SEC-011 | Action outcome falsely reported after timeout/crash | Broker → verifier/audit | Explicit outcome_unknown/partial states; independent postcondition verification; idempotency and recovery semantics | 5 | Kill broker at each lifecycle boundary; verify no false success |
| SEC-012 | Audit event loss, tampering or forged audit identity | Services → audit store | Authenticated writer, durable commit boundary, append-oriented storage, integrity verification, access audit and recovery | 1/4/5 | Crash/power-loss simulation, tamper/reorder/delete, unauthorized writer and restore tests |
| SEC-013 | API key or private credential leaks through logs/UI/prompts | Secret store → adapters/Core/UI | Secret references, redaction, no ordinary readback, scoped access and rotation | 6/11 | Canary-secret scans across logs, traces, prompts, UI responses and export artifacts |
| SEC-014 | Sensitive telemetry sent to unapproved model provider | Evidence/context → provider adapter | Data classification, provider/region allowlist, policy check before request, explicit Owner-controlled transfer settings | 6/8/9 | Provider mock asserts denied C2/C3 transfer; allowlist and policy regression tests |
| SEC-015 | Model tool call or output treated as trusted command | Model adapter → Agent/Policy | Tool calls are proposals only; typed schema validation; Phase 5 policy/broker enforcement | 6/7/5 | Prompt injection, malformed tool-call, unauthorized operation and parameter escalation tests |
| SEC-016 | CEO or Agent privilege escalation through delegation | Organization/task runtime | Delegation cannot expand parent scope; Owner-only grants; direct Owner-to-Agent privacy and identity invariants | 7 | Property tests for scope non-expansion, CEO replacement and cross-Agent isolation |
| SEC-017 | Workforce fallback routes sensitive data to disallowed provider | Scheduler/router → model | Re-run compatibility, classification, allowlist, budget and policy checks for every fallback | 8 | Disallowed fallback and stale capability/resource state tests |
| SEC-018 | Cross-Agent memory leakage | Memory retrieval → Agent context | Scope-tagged memory, per-Agent/task access checks, explicit sharing grants and audit | 9 | Cross-Agent and cross-task negative retrieval tests |
| SEC-019 | Unsupported hypothesis becomes asserted fact | Brain/Reasoning → Investigation/report | Evidence lineage, explicit epistemic type, confidence semantics, conflict/staleness and human review | 9/10 | Contradictory evidence, stale source and unsupported-claim evaluation |
| SEC-020 | Dashboard session or API origin abuse | Browser/CLI/Voice → Core API | Authenticated sessions, origin/CSRF controls as applicable, rate limits, server-side authorization, secure IPC/API exposure | 11 | Session fixation/revocation, CSRF/origin, unauthorized endpoint and secret leakage tests |
| SEC-021 | Voice transcription ambiguity triggers sensitive action | Voice → Agent/Core | Voice is request input only; confirm exact target/operation/parameters through authenticated approval workflow | 11/5 | Ambiguous speech, transcription substitution and replay tests |
| SEC-022 | Lab escape, unintended egress or resource exhaustion | Lab guest → host/network | Enforced isolation, deny-egress, host resource caps, snapshot provenance, emergency stop and cleanup verification | 12 | Egress-denial, escape-boundary, resource exhaustion, emergency-stop and cleanup tests |
| SEC-023 | Malicious scenario/image or compromised dependency | Lab/release supply chain | Pinned image digests, provenance, allowlisted artifacts, license/security review and reproducible build inputs | 12/13 | Image digest mismatch, dependency audit and artifact provenance verification |
| SEC-024 | PFE claims exceed verified capability | Demo/report → evaluator | Requirement-to-evidence traceability, explicit limitations, reproducible tests/benchmarks and review sign-off | 13 | Independent reproduction of demo, benchmark and security evidence |

## 3. Required platform-specific security review

### Windows
- Service identity and service-control access.
- Named-pipe ACL/DACL and peer authentication.
- User/session boundaries and elevation model.
- Secure storage/ACLs for configuration, credentials and audit data.
- Service crash/restart and shutdown behavior.
- Firewall/egress controls for the lab.

### Linux
- Unix-domain socket ownership/mode and peer credentials.
- systemd service identity, unit hardening and capability bounding.
- File/directory permissions and secret-store integration.
- User/session boundaries and privilege separation.
- Service crash/restart and shutdown behavior.
- Network namespace/virtualization egress controls for the lab.

## 4. Risk acceptance and exception handling

- No exception may grant an Agent, model, UI or Python service authority to bypass the Rust broker.
- Any residual risk must identify an Owner, severity, affected version/platform, compensating control, expiry/review date and acceptance record.
- Critical/high findings block release unless the Owner explicitly records a justified exception and the PFE evaluator can see it.
- A test skipped due to unavailable platform infrastructure is an open verification gap, not a pass.
- A documentation review is not a substitute for an adversarial test.

## 5. Completion criteria

The matrix is ready for phase-level sign-off only after each row has:
1. A threat-model reference and explicit assumptions.
2. A concrete control specification and component owner.
3. A deterministic positive/negative test ID.
4. A recorded test result and artifact path.
5. A residual-risk disposition.

No implementation or test execution is claimed by this planning document.
