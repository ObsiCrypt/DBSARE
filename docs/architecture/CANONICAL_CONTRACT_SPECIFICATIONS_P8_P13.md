# Canonical Contract Specifications — Phases 8–13

**Status:** Field-level canonical design draft — documentation only  
**Authority:** `plan.md`, `docs/MASTER_ARCHITECTURE.md`, phase plans, and [Phases 5–13 Owner Decision Baseline](../roadmap/PHASES_5_13_OWNER_DECISION_BASELINE.md)  
**Purpose:** Extend the Phase 4–7 contract template to workforce, memory/reasoning, investigation, interfaces, controlled lab, and PFE/release domains.  
**Important:** These are normative field specifications, not generated JSON Schemas or evidence of implementation.

## 1. Shared contract rules

Every record below uses a versioned contract identity and, where persisted, a stable record ID and revision. Domain-specific fields are not duplicated merely to satisfy a common envelope.

Common metadata where applicable:
- `schema_version`: required semantic version of the contract.
- `id`: required stable identifier; UUIDv7 or the repository-approved ID profile, never display text.
- `revision`: required monotonic record revision for mutable projections.
- `created_at`, `updated_at`: UTC timestamps; source-observed time remains separate.
- `owner_scope`: explicit Owner/Agent/department/task/system scope as applicable.
- `classification`: required data class; unknown input is handled as C2 until reviewed.
- `provenance`: producer/service identity, source references, rule/config version and correlation/causation references.
- `audit_refs`: references to audit records; never inline credentials or private key material.

Contract invariants:
1. IDs are opaque and stable; names/labels are not identity.
2. Unknown enum values, unsupported major versions and malformed required fields are rejected or quarantined, never partially trusted.
3. Required/optional/null semantics are explicit; absent, null and empty are not interchangeable.
4. Units, ranges, maximum sizes, collection limits and timestamp semantics must be pinned in the eventual JSON Schema/ADR.
5. All external/imported text and model output is untrusted data, not executable policy or instruction.
6. State transitions use revision checks and emit attributable audit events.
7. References resolve only within the caller's authorized scope; existence must not leak across scopes.
8. Deletion and expiry propagate to indexes, caches and derived artifacts under the versioned retention policy.

## 2. Phase 8 — Model workforce

### 2.1 Model Group
**Canonical purpose:** Versioned eligibility and routing container for Model references.

Required fields:
- `group_id`, `revision`, `display_name`, `purpose`, `lifecycle_state`.
- `owner_scope`, `created_by`, `created_at`, `updated_at`.
- `members[]`: model ID + model revision + enabled state; no duplicated credentials or model artifacts.
- `eligibility`: required capabilities/modalities, minimum context, allowed providers/runtimes/regions, permitted classifications, health requirements and resource profile reference.
- `routing_profile_ref`, `concurrency_limit_ref`, `fallback_policy_ref`.
- `audit_refs[]`.

Invariants: membership does not confer permissions; disabled, unproven or policy-ineligible members cannot be selected. A group revision pins exact member revisions and routing policy.

### 2.2 Assignment
Required fields:
- `assignment_id`, `revision`, `subject_type`, `subject_ref` (Agent/role/department/task class/system service).
- `target_type`, `target_ref` (Model or Model Group).
- `mode` (manual/group/automatic/hybrid), `priority`, `precedence_class`.
- `valid_from`, `valid_until`, `enabled`, `owner_override`.
- `constraints`: capability, classification, provider, region, context, budget and resource profile.
- `created_by`, `approved_by`, `policy_revision`, `audit_refs[]`.

Invariants: assignment cannot grant tool or data permissions; explicit Owner override is attributable and bounded. Expired or disabled assignments are not eligible.

### 2.3 Routing Decision
Required fields:
- `decision_id`, `request_id`, `task_id`, `requester_ref`, `requested_capabilities[]`, `classification`.
- `assignment_revisions[]`, `routing_policy_revision`.
- `candidates[]`: model/runtime/endpoint revision, eligibility result, typed denial codes and proof freshness.
- `selected_candidate` or typed `unavailable_reason`.
- `resource_snapshot_ref`, `resource_freshness`, `reservation_ref`, `budget_reservation_ref`.
- `fallback_parent_decision_ref`, `decision_reason_codes[]`, `decided_at`, `expires_at`, `correlation_id`.

Invariants: candidate ordering and tie-breaks are deterministic; no hard constraint is relaxed by fallback; decision is persisted before dispatch.

### 2.4 Resource Reservation
Required fields:
- `reservation_id`, `request_id`, `task_id`, `model_runtime_ref`.
- `resource_dimensions[]`: typed resource, amount, unit, measured/estimated basis.
- `host_ref`, `telemetry_snapshot_ref`, `observed_at`, `freshness_state`.
- `admission_state`, `lease_expires_at`, `concurrency_slot_ref`.
- `released_at`, `release_reason`, `audit_refs[]`.

Invariants: reservation has one authoritative owner; lease expiry and crash recovery prevent double admission; release is idempotent.

### 2.5 Usage Ledger Entry
Required fields:
- `usage_id`, `request_id`, `task_id`, `agent_ref`, `model_ref`, `provider_ref`, `endpoint_ref`, each with relevant revision.
- `input_tokens`, `output_tokens`, `token_source` (provider_reported/local_estimate/unavailable).
- `latency_ms`, `queue_time_ms`, `runtime_duration_ms`, `resource_duration`.
- `cost_amount`, `currency`, `cost_source` (provider_reported/estimated/invoice_confirmed/unknown).
- `price_source_ref`, `calculation_version`, `reconciliation_state`, `source_response_ref`, `recorded_at`.

Invariants: unknown is not zero; estimates are never invoice-confirmed; source response retention follows classification policy; immutable ledger corrections are compensating entries, not silent overwrite.

## 3. Phase 9 — Brain, Memory and Reasoning

### 3.1 Knowledge Entity
Required fields:
- `entity_id`, `entity_type`, `canonical_label`, `aliases[]`.
- `scope_ref`, `visibility_policy_ref`, `classification`.
- `first_seen_at`, `last_seen_at`, `source_time_uncertainty`.
- `validity_state`, `supersedes_ref`, `evidence_refs[]`, `resolution_rule_ref`.

Invariants: label is not identity; entity resolution is explainable and reversible; merge/split retains lineage.

### 3.2 Knowledge Relationship
Required fields:
- `relationship_id`, `predicate`, `source_entity_ref`, `target_entity_ref`.
- `valid_from`, `valid_to`, `observed_at`, `status`.
- `evidence_refs[]`, `derivation_rule_ref`, `confidence`, `cardinality_profile_ref`.

Invariants: predicate is typed and directed; endpoint types and cardinality are validated; historical/disputed/superseded relationships are retained as policy permits.

### 3.3 Knowledge Assertion
Required fields:
- `assertion_id`, typed `claim` (subject/predicate/object or schema-defined claim).
- `epistemic_class` (observed/normalized/inferred/hypothesis/recommendation/verified_outcome).
- `supporting_evidence_refs[]`, `contradicting_evidence_refs[]`.
- `source_reliability`, `confidence_type`, optional `confidence_value`, `assumptions[]`, `uncertainty`.
- `scope_ref`, `classification`, `created_at`, `review_condition`, `supersedes_ref`.

Invariants: numeric confidence requires declared scale and calibration; model self-confidence is not calibrated probability; recommendation is not factual assertion or execution authority.

### 3.4 Memory Item
Required fields:
- `memory_id`, `owner_scope`, `category`, `purpose`.
- `content_ref` or structured `content` (never secret material), `source_refs[]`, `provenance`.
- `classification`, `sensitivity`, optional `consent_or_approval_ref`.
- `created_at`, `last_accessed_at`, `expires_at`, `retention_policy_version`.
- `validation_state`, `confidence_semantics`, `deduplication_key`, `supersedes_ref`.
- `access_policy_ref`, `deletion_state`, `derived_index_refs[]`.

Invariants: private by default; sharing is explicit; embedding/vector entries are indexes, never authoritative records; deletion includes derived indexes/caches subject to holds.

### 3.5 Hypothesis
Required fields:
- `hypothesis_id`, `case_or_task_ref`, `claim`, `status`.
- `supporting_refs[]`, `contradicting_refs[]`, `alternative_hypothesis_refs[]`.
- `assumptions[]`, `missing_evidence[]`, `confidence_type`, optional `confidence_value`, `evaluation_method`.
- `model_or_rule_provenance`, `reviewer_ref`, `decision_history[]`.

Invariants: competing explanations and disconfirming evidence remain visible; hypothesis is not silently promoted to observed fact.

## 4. Phase 10 — Investigation and Cyber Intelligence

### 4.1 Investigation Case
Required fields:
- `case_id`, `schema_version`, `revision`, `title`, `objective`, `case_type`.
- `severity`, `priority` with versioned semantics; `owner_ref`, `requester_ref`, `assigned_agent_refs[]`, `reviewer_ref`.
- `authorized_scope`, `excluded_scope[]`, `time_window`.
- `trigger_refs[]`, `evidence_refs[]`, `hypothesis_refs[]`, `timeline_refs[]`, `evidence_request_refs[]`, `intelligence_finding_refs[]`.
- `lifecycle_state`, `transition_history[]`, `pause_or_block_reason`.
- `policy_decision_refs[]`, `approval_refs[]`, `report_revision_ref`, `evidence_snapshot_digest`, `closure_reason`.
- `created_at`, `updated_at`, `closed_at`, `audit_correlation_id`.

Invariants: scope is immutable for an active collection request; scope expansion requires a new policy decision; stale concurrent updates fail revision checks.

### 4.2 Timeline Event
Required fields:
- `timeline_event_id`, `case_ref`, `source_evidence_ref`, `source_ref`.
- `source_event_time`, `ingested_at`, `normalized_utc_time`, `time_quality`.
- `original_timezone_or_offset`, optional `clock_skew_estimate`, `ordering_confidence`, `deterministic_tie_break`.
- `event_type`, `entity_refs[]`, `classification`, `integrity_ref`.

Invariants: source time is never overwritten; ambiguous ordering remains ambiguous; normalized time is a derived field with transformation provenance.

### 4.3 Hypothesis and Finding
Hypothesis fields:
- `hypothesis_id`, `case_revision_ref`, `claim`, `category`, `supporting_refs[]`, `refuting_refs[]`.
- `assumptions[]`, `alternatives[]`, `missing_evidence[]`, `confidence_type/value/rationale`, `calibration_status`.
- `status`, `model_or_rule_provenance`, `reviewer_ref`, `decision_history[]`.

Finding fields:
- `finding_id`, `statement`, `epistemic_type` (observed/derived/inferred/recommendation).
- `evidence_snapshot_refs[]`, `transformation_rule_ref`, `source_reliability`, `confidence_semantics`, `uncertainty`.
- `impact_scope`, `limitations[]`, `reviewer_disposition`, `related_hypothesis_refs[]`, `timeline_refs[]`.

Invariants: model-generated inference cannot be labelled observed; recommendation remains separate from finding/action proposal.

### 4.4 Evidence Request
Required fields:
- `request_id`, `case_ref`, `task_ref`, `requester_ref`.
- `evidence_type`, `target_ref`, `time_range`, `justification`, `supporting_hypothesis_or_finding_refs[]`.
- `required_capability`, `permitted_classification`, `collector_ref`, bounded `parameters`.
- `policy_decision_ref`, `approval_ref`, `deadline`, `cancellation_state`.
- `result_evidence_refs[]`, `denial_or_unavailable_reason`.

Invariants: planner cannot invoke OS collection directly; Phase 5 authorization and Phase 3 capability boundary are mandatory.

### 4.5 Intelligence Source and Result
Source fields:
- `source_id`, `source_type`, `endpoint_ref`, `owner_approval_ref`, `allowed_query_scope`, `classification`.
- `rate_limit_profile`, `timeout_profile`, `pagination_profile`, `cache_retention_policy`.
- `attribution_requirements`, `license_terms_review_ref`, `last_reviewed_at`.
- `reliability_methodology`, `known_limitations[]`, `confidence_scale`, `adapter_version`, `normalization_version`.

Result fields:
- `result_id`, `source_ref`, secret-free `query_parameters`, `retrieved_at`, `source_reference`.
- `raw_digest`, `normalized_digest`, `attribution`, `confidence_basis`, `expires_or_revalidate_at`.

Invariants: source reliability, result confidence and hypothesis confidence are distinct; external content is untrusted and never ground truth without corroboration.

### 4.6 Report Revision
Required fields:
- `report_id`, `revision`, `case_revision_ref`, `scope_snapshot`.
- `evidence_snapshot_refs[]`, `timeline_normalization_version`, `correlation_rule_versions[]`, `analysis_rule_versions[]`.
- `model_provider_adapter_versions[]`, `hypothesis_finding_revisions[]`, `review_decisions[]`.
- `classification`, `redaction_profile_ref`, `generated_at`, `authoring_service_ref`, `report_digest`.
- `limitations[]`, `unknowns[]`, `conflicts[]`, `excluded_data[]`.

Invariants: report revision pins all inputs; changes create a new revision; exported/signed revisions are never overwritten.

## 5. Phase 11 — Dashboard and Interfaces

### 5.1 API Operation
Required fields:
- `operation_id`, `api_version`, `operation_name`, `operation_kind` (read/command/stream).
- `authenticated_principal_ref`, `authorization_scope`, `classification`.
- `request_schema_ref`, `response_schema_ref`, `idempotency_key` for state changes.
- `deadline`, `cancellation_ref`, `pagination_profile`, `rate_limit_profile`.
- `correlation_id`, `audit_policy_ref`, `error_contract_version`.

Invariants: read permission is not action permission; server-side authorization is mandatory; mutations use idempotency/revision checks; API clients cannot bypass Phase 5.

### 5.2 Session
Required fields:
- `session_id`, `principal_ref`, `authentication_method`, `issued_at`, `expires_at`, `last_authenticated_at`.
- `session_state`, `revoked_at`, `device_or_process_binding` where supported.
- `privilege_context`, `reauthentication_required_for[]`, `audit_refs[]`.

Invariants: server-side expiry/revocation; no credentials in URLs/logs; logout clears client cache but does not replace server revocation.

### 5.3 UI Event Envelope
Required fields:
- `event_id`, `schema_version`, `sequence_or_cursor`, `event_type`.
- `owner_scope`, `visibility_classification`, `entity_type`, `entity_ref`, `entity_revision`.
- `occurred_at`, `correlation_id`, `causation_ref`.
- bounded `payload_projection` or `payload_ref`.

Invariants: stream is reauthorized on reconnect; duplicate/missed sequence triggers authorized snapshot refresh; event payload is not unrestricted raw object data.

## 6. Phase 12 — Controlled Cyber Lab

### 6.1 Scenario Manifest
Required fields:
- `scenario_id`, `revision`, `title`, `purpose`, `safety_classification`.
- `author_ref`, `owner_approval_ref`, `allowed_operator_refs[]`.
- `target_images[]`: immutable image ID/digest, OS/version and provenance.
- `topology_ref`, `virtual_networks[]`, bounded guest-to-guest rules, default-deny egress policy.
- `resource_caps`: CPU, RAM, disk, process count, network rate and wall-clock duration.
- `start_conditions`, deterministic `seed`, `event_schedule`, allowed simulator operation IDs.
- `expected_evidence_types[]`, `ground_truth_events[]`, `evaluation_rules[]`.
- `secret_policy`, `snapshot_refs[]`, `reset_procedure`, `emergency_stop_profile`.
- `artifact_policy`, `classification`, `retention_policy_ref`, `integrity_manifest_ref`.
- `compatibility_requirements`, `known_nondeterminism[]`.

Invariants: strict schema and policy validation precede provisioning; arbitrary shell scripts or unreviewed executable payloads are prohibited as scenario definitions; only explicitly approved synthetic/controlled assets are eligible.

### 6.2 Lab Run
Required fields:
- `run_id`, `scenario_revision_ref`, `host_runtime_ref`, `image_digest_snapshot[]`.
- `lifecycle_state`, `state_history[]`, `started_at`, `ended_at`.
- `isolation_verification_refs[]`, `network_policy_digest`, `resource_observation_refs[]`.
- `emergency_stop_state`, `cleanup_state`, `cleanup_verification_refs[]`.
- `artifact_refs[]`, `ground_truth_result_ref`, `evaluation_result_ref`, `outcome_unknown_reason`.

Invariants: host verifies isolation; guest cannot self-attest; unknown isolation blocks start; cleanup failure remains `cleanup_required` and blocks unsafe reuse.

### 6.3 Lab Result / Artifact
Required fields:
- `result_id`, `run_ref`, `artifact_type`, `source_trust`, `classification`.
- `content_ref`, `digest`, `created_at`, `producer_ref`, `collection_method`.
- `ground_truth_relation`, `evaluation_rule_ref`, `redaction_profile_ref`, `retention_policy_ref`.

Invariants: guest-produced data is untrusted; artifact provenance identifies host-side collection; export requires Phase 4 classification and applicable Phase 5 approval.

## 7. Phase 13 — PFE Demonstration and Hardening

### 7.1 Requirement Evidence Link
Required fields:
- `requirement_id`, `claim_text`, `owning_phase`, `architecture_decision_refs[]`.
- `implementation_commit`, `repository_path`, `test_or_benchmark_refs[]`.
- `environment_manifest_ref`, `raw_artifact_refs[]`, `summary_report_ref`, `checksums[]`.
- `limitations[]`, `exclusions[]`, `residual_risk_refs[]`, `reviewer_acceptance_ref`, `accepted_at`.

Invariants: documentation/screenshot alone is not implementation evidence; claim must be reproducible from pinned code, environment and artifacts.

### 7.2 Benchmark Manifest and Result
Manifest fields:
- `benchmark_id`, `revision`, `objective`, `requirement_refs[]`.
- `build_commit`, `configuration_digest`, `toolchain_versions`, `dependency_manifest_ref`.
- `environment`: OS, hardware, CPU/RAM/GPU/VRAM/storage and power profile.
- `dataset_or_scenario_ref`, `workload_profile`, `warmup`, `run_count`, `cooldown`.
- `measurement_source`, `clock_method`, `sampling_interval`, `measurement_overhead`.
- `metrics[]`, `statistical_method`, `outlier_policy`, `variance`, optional `confidence_interval`.
- `raw_data_ref`, `analysis_version`, `acceptance_threshold_ref`, `approval_ref`.

Result fields:
- `benchmark_run_id`, `manifest_ref`, `started_at`, `completed_at`, `samples[]`.
- `summary_metrics`, `deviation_from_threshold`, `environment_deviation`, `result_state`.

Invariants: no threshold without Owner/evaluator approval; raw data and analysis version are retained; unsupported hardware/environment deviation invalidates direct comparison.

### 7.3 Security Finding / Risk Disposition
Required fields:
- `finding_id`, `severity`, `component_ref`, `platform`, `version`.
- `reproduction_ref`, `impact`, `preconditions`, `remediation`, `verification_test_ref`.
- `disposition` (open/remediated/mitigated/accepted/false_positive), `risk_owner_ref`.
- `compensating_controls[]`, `accepted_reason`, `expires_at`, `review_at`, `evaluator_disclosure_ref`.

Invariants: critical/high risks block release unless explicit time-bounded Owner acceptance and evaluator-visible disclosure; accepted risk is not labelled fixed.

### 7.4 Release Evidence
Required fields:
- `release_id`, `version`, `source_commit`, `working_tree_state`.
- `build_environment_ref`, `reproducibility_level`, `dependency_inventory_ref`, `license_report_ref`, `sbom_ref`.
- `artifact_refs[]`, `artifact_digests[]`, optional `signature_ref`, `signing_trust_root_ref`.
- `platform_support_matrix`, `upgrade_rollback_evidence_refs[]`, `release_notes_ref`, `known_issues[]`.

Invariants: signing is not claimed without a verified trust root; release artifacts exclude secrets and unredacted private evidence; source/build provenance is explicit.

## 8. State and error semantics

- Persisted mutable projections use optimistic concurrency; stale revisions return a typed conflict.
- Long-running work returns stable request/task/run IDs and exposes cancellation as a requested state, not proof that work stopped.
- Unknown outcomes remain explicit and require reconciliation; never convert timeout to success/failure without evidence.
- Every denial has a stable machine-readable reason code plus safe human-readable explanation.
- Retry is bounded, idempotent where possible, and cannot duplicate reservations, approvals, actions, or lab runs.

## 9. Required fixture families

Each contract requires versioned positive, negative, boundary and compatibility fixtures:
- Missing/extra/prohibited fields; absent vs null vs empty; wrong primitive/type; unknown enum; unsupported major version.
- Maximum and one-over-limit payloads, string/array/nesting bounds, malformed encoding and invalid timestamps.
- Cross-scope reference, unauthorized reference, expired/revoked grant, stale revision and duplicate idempotency key.
- Contradictory evidence, unknown confidence, stale capability/resource proof, unknown usage/cost and ambiguous time ordering.
- Concurrent assignment/routing changes, reservation lease expiry, scheduler crash and orphan reconciliation.
- Lab manifest with unapproved image, external egress, missing emergency stop, cap violation and cleanup failure.
- PFE claim without commit/test artifact, benchmark without raw data, unsigned artifact falsely labelled signed, and unresolved critical/high risk.

## 10. Compatibility and implementation handoff

- These field drafts are not canonical machine schemas until each domain owner freezes required/optional/null/prohibited semantics, size limits, enums and compatibility policy in versioned JSON Schema.
- Schema generation, code changes, dependency additions and test execution remain blocked by the root preparation gate.
- Phase 8 consumes Phase 6 registry/capability and Phase 7 Agent/task contracts; Phase 9 consumes Phase 4 evidence and Phase 7 scopes; Phase 10 consumes Phase 4 evidence and Phase 5 collection authorization; Phase 11 exposes only authorized Core projections; Phase 12 emits evidence under Phase 4/5 policy; Phase 13 consumes all phase evidence.
- No contract may grant authority, bypass classification, or convert model-generated claims into observed facts.
