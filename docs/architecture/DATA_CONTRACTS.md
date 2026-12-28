# Data Contracts

**Canonical target architecture:** ../MASTER_ARCHITECTURE.md  
**Status:** Conceptual contracts; schema versions must be created and tested before implementation.

DBSARE uses explicit contracts between platform collectors, Rust infrastructure, Python application services, evidence processing, Brain, Memory, reasoning, investigation, organization, model routing, policy, execution, and reporting.

## Contract categories

### Cybersecurity
Evidence, Evidence Reference, Host, Service, Port, Process, User, Network Connection, DNS Event, File Event, Vulnerability, Alert, Incident, Investigation, Hypothesis, Observation, Action Proposal, Verification Result.

### Organization
Organization, Department, Agent Identity, Agent Role, Agent Capability, Agent Context Scope, Task, Delegation, Task Result, Conversation Reference, Approval Request.

### Models
Provider, Model, Artifact, Runtime, Adapter, Capability Profile, Model Group, Assignment, Routing Decision, Model Health, Usage Record, Cost Record, Resource Metric.

### Security and operations
Permission Grant, Permission Request, Approval Receipt, Execution Request, Execution Result, Audit Event, Service Health, Error Envelope, Platform Capability.

## Common metadata

Where applicable: stable identifier, schema version, timestamp, source/actor, provenance, correlation ID, parent task ID, confidence, sensitivity, expiry, and related entity identifiers.

## Semantic distinctions

Observed Fact; Derived Fact; Hypothesis; Inference; Recommendation; Action Proposal; Authorized Action; Verified Outcome.

## Contract requirements

- Explicit versioning and compatibility policy.
- Defined units, timestamps, nullability, limits, and validation.
- Bounded payload size and timeout.
- Provenance and actor identity.
- Idempotency keys for state-changing requests.
- Sensitivity labels and retention rules.
- Unknown fields handled according to version policy.
- Unknown or unsupported schema versions fail safely.

## Cross-language rule

Rust and Python exchange contracts, not private in-memory structures. See CROSS_LANGUAGE_CONTRACTS.md.
