# Data Flow

**Canonical target architecture:** ../MASTER_ARCHITECTURE.md

## 1. Telemetry and evidence pipeline

~~~text
Windows/Linux Observation
 → Native Platform Collector
 → Event Envelope
 → Validation / Parsing
 → Normalization
 → Evidence Record + Provenance
 → Evidence Store
 → Correlation
 → Environment Model / Brain
 → Reasoning
 → Investigation
 → Report / Recommendation
~~~

## 2. Agent task pipeline

~~~text
Owner Request
 → Direct Employee or CEO
 → Task Validation
 → Capability / Permission Context
 → Model Group and Model Routing
 → Agent Execution
 → Optional Delegation / Consultation
 → Result Validation
 → Owner-facing Result
 → Audit / Scoped Memory
~~~

CEO is optional in the direct Owner-to-Employee path. Delegation does not increase authority.

## 3. Action pipeline

~~~text
Agent Recommendation
 → Structured Action Proposal
 → Python Workflow Validation
 → Rust Enforcement Broker
 → Identity / Scope / Policy / Approval Checks
 → Bounded Authorized Execution
 → Result Validation
 → Independent Verification
 → Audit
 → Investigation Outcome / Memory
~~~

## 4. Model routing pipeline

Task requirements → eligible model capabilities → provider/runtime health → data policy → budget/resource limits → routing decision → request → usage/performance record.

## 5. Trust boundary

Raw external observations enter as untrusted data. Parsing and normalization create structured representations, but semantic claims remain subject to provenance and confidence evaluation. Model output is never authorization.
