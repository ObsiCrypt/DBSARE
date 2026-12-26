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
