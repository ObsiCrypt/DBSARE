# Repository Status

**Authority:** GitHub repository ObsiCrypt/DBSARE is the sole source of truth for project state.

## Status policy

- This document describes the repository state only.
- WSL, another local checkout, external folders, and separate research repositories are not competing implementation authorities.
- A file, interface, diagram, or roadmap item does not prove production completeness.
- Implemented means the relevant implementation exists in this repository.
- Validated means reproducible tests/checks have passed and their evidence is recorded.
- Proposed and Planned work must not be described as implemented.

## Reviewed repository baseline

The repository contains a Python foundation with modules for Core, Brain, Memory, Evidence, Reasoning, Correlation, Investigation, Policy, Audit, storage, configuration, service/health, reporting, voice contract, GUI boundary, CLI, an OpenAI-compatible backend, and a JSON-file collector.

The repository also contains architecture, security, testing, roadmap, research, Linux, lab, GUI, and voice documentation.

The reviewed baseline contains no Rust source files and no Cargo workspace. The current Python package metadata is in pyproject.toml.

## Capability status

| Capability | Repository state | Qualification |
|---|---|---|
| Python foundation | Present | Foundation; validate tests before production claims |
| Rust runtime | Not present | Proposed target |
| Windows native telemetry | Not present in reviewed tree | Proposed target |
| Linux native telemetry | Limited/documented foundation | Do not infer full collector coverage |
| Evidence pipeline | Foundation present | Strengthen provenance, integrity, and lifecycle |
| Brain / Environment | Foundation present | Not production-complete |
| Memory | Abstraction and SQLite foundation | Validate lifecycle and concurrency |
| Reasoning / Correlation | Foundation present | Expand evaluation and provenance |
| Investigation | State machine/planner foundation | Validate end-to-end behavior |
| Policy / Audit | Foundation present | Final enforcement architecture remains planned |
| LLM abstraction | Foundation present | Current adapter coverage is limited |
| Universal model registry | Not present as complete system | Proposed |
| Model groups/assignments | Not present | Proposed |
| Organization / CEO / Employees | Not present | Proposed |
| Workforce dashboard | Placeholder/boundary only | Proposed |
| Voice | Contract/foundation only | Adapters not complete |
| Controlled lab | Synthetic scenario foundation | Full isolated deployment not complete |

## Current implementation discipline

All new implementation claims must cite repository paths and tests. Update this document and docs/roadmap/PHASE_STATUS.md when the GitHub state changes. Do not use external local state to override repository evidence.

## Canonical documents

- docs/MASTER_ARCHITECTURE.md — architectural source of truth.
- plan.md — execution source of truth.
- docs/architecture/DECISION_REGISTER.md — accepted, proposed, and open decisions.
- docs/roadmap/MASTER_IMPLEMENTATION_ROADMAP.md — phase deliverables and exit criteria.
