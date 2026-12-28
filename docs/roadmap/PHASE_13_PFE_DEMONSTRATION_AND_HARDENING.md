# Phase 13 — PFE Demonstration and Hardening

**Planning status:** Engineering blueprint — documentation only  
**Authority:** `plan.md`; references: `docs/research/PFE_SCOPE.md`, `docs/testing/`

## Objective
Prepare a reproducible, defensible PFE demonstration and harden the complete system against security, reliability, performance, portability and operational failures. Claims must be supported by recorded repository evidence.

## Deliverables
- Final architecture and implementation traceability.
- Reproducible Windows/Linux setup and deployment instructions.
- Versioned demo scenarios, datasets, ground truth and expected outputs.
- Performance and resource benchmarks with hardware/software context.
- Security assessment and adversarial test report.
- Reliability, recovery and data-integrity report.
- Known limitations, residual risks and future-work register.
- PFE presentation/demo script and evidence package.
- Release checklist, versioning and artifact provenance.

## Hardening domains
**Security:** Review identity, permissions, approval binding, Rust broker bypass resistance, IPC peer controls, secret storage, prompt injection, untrusted evidence, audit integrity, dependency vulnerabilities and lab isolation.

**Reliability:** Exercise process crashes/restarts, partial writes, database corruption, disk full, IPC disconnects, provider outage, rate limiting, queue saturation, cancellation, clock changes and backup restore.

**Performance/resources:** Measure telemetry throughput/loss, ingestion latency, evidence query latency, correlation cost, model routing overhead, investigation duration, dashboard responsiveness, startup time, idle/peak CPU and RAM, GPU/VRAM and storage growth. Report hardware/workload and do not extrapolate beyond tested conditions.

**Portability:** Validate Windows and Linux independently. Record unsupported capabilities rather than claiming parity. Verify installation, service lifecycle, paths, permissions, packaging, upgrade and rollback.

**Quality:** Run static analysis, formatting, type/schema validation, dependency/license checks, test coverage review, documentation link checks and reproducible builds.

## Benchmark methodology
For each benchmark define objective, environment, hardware, OS, software versions, dataset/scenario, warm-up, repetitions, measurement method, percentile statistics, variance, resource limits and acceptance threshold. Separate model quality from deterministic system behavior. Preserve raw artifacts.

## PFE demonstration sequence
1. Show platform and service health.
2. Generate a controlled lab scenario.
3. Collect Windows/Linux telemetry.
4. Preserve evidence and provenance.
5. Build environment relationships and timeline.
6. Run an investigation with competing hypotheses and uncertainty.
7. Show CEO/employee workflow and model assignment modes.
8. Demonstrate a policy-denied action and an approved bounded action only if safely implemented.
9. Verify postconditions and inspect audit records.
10. Present metrics, limitations and reproducibility artifacts.

## Proposed project structure
```text
docs/{release,security,performance,reliability,pfe}/
benchmarks/{manifests,results,raw}/
lab/scenarios/
artifacts/checksums/
```

## Acceptance evidence
Every requirement maps to a test, benchmark, review artifact or explicit accepted limitation. Each result records commit SHA, workflow/run ID where applicable, environment, tool versions, timestamp and artifact checksum. A green CI badge alone is not proof of full system acceptance.

## Exit criteria
- [ ] All approved Phase 0–12 exit criteria are met or explicitly accepted as limitations.
- [ ] Windows/Linux build, test, installation and recovery evidence is reproducible.
- [ ] Security threat model is re-reviewed against actual implementation.
- [ ] No unresolved critical/high security issue remains without Owner-approved mitigation.
- [ ] Performance/resource targets are measured on documented hardware.
- [ ] Controlled-lab scenarios are repeatable and safe.
- [ ] Demo data and reports have provenance and integrity checks.
- [ ] README, architecture, user/developer docs and PFE materials match actual behavior.
- [ ] Known limitations and residual risks are explicit.
- [ ] Release artifacts are versioned, checksummed and reproducible.

## Dependencies
Depends on all prior phases and uses Phase 12 for repeatable ground truth. Phase 13 is verification/hardening, not a substitute for unfinished implementation. Completion requires evidence, not documentation alone.

## Detailed engineering specification

### 1. Requirements-to-evidence chain

Every PFE claim receives a stable requirement ID and links to:
- Architecture/ADR decision and owning phase.
- Implemented repository path and commit SHA.
- Test/benchmark/security review ID and exact workflow/run.
- Environment (OS, hardware, runtime/toolchain and dependency versions).
- Raw result artifact, summary report and checksum.
- Known limitations, exclusions and residual-risk disposition.
- Reviewer/Owner acceptance record and date.

A document or screenshot without reproducible underlying evidence is supporting material, not proof of implementation quality.

### 2. Benchmark protocol

Each benchmark manifest defines:
- Benchmark ID/version, objective and requirement IDs.
- Build commit, configuration digest and dependency/toolchain versions.
- OS, hardware model, CPU/RAM/GPU/VRAM/storage and power/performance mode.
- Dataset/scenario version, input size and workload distribution.
- Warm-up procedure, run count, cooldown and environmental controls.
- Measurement source, clock method, sampling interval and overhead.
- Metrics: throughput, p50/p95/p99 latency, error/loss rate, peak/steady CPU/RAM/VRAM, disk growth and recovery time as applicable.
- Statistical treatment, outlier policy, variance and confidence interval where justified.
- Raw data location, checksum and analysis script/version.
- Acceptance threshold and approval reference.

Thresholds are not invented by the engineering plan. The Owner approves target values after baseline measurements on the actual target hardware and representative workload.

### 3. Security hardening and residual-risk process

- Re-run the security traceability matrix against implemented code and actual deployment boundaries.
- Review authentication, IPC ACLs, Rust broker bypass resistance, operation allowlist, approvals, audit durability, secrets, provider data transfer, memory isolation, dashboard sessions and lab containment.
- Findings include unique ID, severity, affected component/platform/version, reproduction, impact, exploit preconditions, remediation, verification test and owner.
- Critical/high findings block PFE release unless explicitly accepted by the Owner with rationale, compensating control, expiry/review date and evaluator-visible disclosure.
- Dependency vulnerabilities are assessed for reachability, exploitability, fix availability and transitive impact; exceptions are recorded.
- Penetration/adversarial testing is limited to DBSARE-owned components and the approved isolated lab.

### 4. Reliability and recovery protocol

For every critical service, define startup/readiness, shutdown, crash/restart, state recovery, dependency outage and degraded mode. Inject:
- Process termination at each persistence/action lifecycle boundary.
- Disk full, partial write and database corruption.
- IPC disconnect, malformed peer message and delayed response.
- Provider outage, rate limit and unknown request outcome.
- Clock drift/change and expired credentials/approvals.
- Backup restore and migration rollback.
- Queue saturation, resource pressure and cancellation races.

Record recovery time, lost/duplicated work, integrity status, residual state and operator action. Never describe an unknown external outcome as successful.

### 5. Release and supply-chain evidence

The release process must define:
- Versioning and release candidate identity.
- Source commit and clean/dirty working tree status.
- Reproducible build inputs and build environment.
- Dependency inventory and license notices.
- SBOM format/tool and vulnerability scan policy.
- Artifact checksums and signature/provenance approach, selected through an ADR.
- Installer/package integrity, upgrade and rollback behavior.
- Windows/Linux artifact separation and platform-specific limitations.
- Release notes, known issues, support matrix and verification report.

Signing keys are never stored in the repository or ordinary CI logs. If signing is not implemented, state that explicitly rather than imply verified publisher identity.

### 6. PFE demonstration evidence package

The package should contain:
- Final architecture and ADR index.
- Requirement/acceptance traceability matrix.
- Windows/Linux build and test evidence.
- Phase 3 telemetry and Phase 4 evidence provenance examples.
- Phase 5 policy-denied and safely approved operation traces, only if implemented and approved.
- Model adapter/capability and Agent/workforce workflows.
- Investigation report with evidence lineage and uncertainty.
- Phase 12 scenario manifest, ground truth and isolation proof.
- Performance/resource benchmark raw data and analysis.
- Security findings, limitations and risk dispositions.
- Reproduction guide, environment versions and checksums.

Every artifact has classification and redaction review before inclusion in a public PFE submission.

### 7. PFE demonstration gate

A demo step is permitted only when:
- The relevant phase implementation is complete enough for the claim.
- Its tests and platform support are recorded.
- The scenario is safe and authorized.
- Any action is constrained by Phase 5 and independently verified.
- Expected and observed results are defined.
- Failure/rollback and cleanup behavior are rehearsed.

If a feature is not implemented, demonstrate the limitation honestly; do not simulate a successful result as if it were live functionality.

### 8. Phase 13 additional acceptance requirements

- Every PFE claim has a stable requirement ID and traceable artifact chain.
- Benchmark thresholds are approved and measured on documented hardware.
- Raw benchmark data and analysis are retained with checksums.
- Security findings have severity, remediation/exception and verification evidence.
- Windows/Linux setup is independently reproduced from clean environments.
- Recovery tests document data loss, duplicate work and unknown outcomes.
- Release artifacts include a reviewed dependency/license inventory and provenance/integrity data.
- Public PFE artifacts pass classification, redaction and secret scans.
- Final presentation states unsupported features, platform gaps and residual risks.

### 9. Owner/evaluator decisions still open

1. What exact PFE claims and evaluation rubric must the final demo satisfy?
2. Which hardware is the official benchmark target and what upgrade assumptions are permitted?
3. What numeric latency, throughput, resource and reliability thresholds are acceptable?
4. Is artifact signing required for the academic submission, and which trust root is acceptable?
5. Which security review depth is expected (internal adversarial review, external review or both)?
6. Which data can appear in the submitted report, screenshots and public repository?
7. What reproducibility level is required: repeatable local setup, clean-machine setup or independent evaluator reproduction?
