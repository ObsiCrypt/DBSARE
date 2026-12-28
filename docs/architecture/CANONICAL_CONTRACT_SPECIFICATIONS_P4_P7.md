# Canonical Contract Specifications — Phases 4–7

**Status:** Draft field-level specifications — documentation only  
**Authority:** `plan.md`, Master Architecture, accepted ADRs, owning phase plans  
**Scope:** Canonical semantic definitions for the first high-risk contract families in Phases 4–7. This document is not a JSON Schema, database schema, or implementation artifact.

## 1. Normative conventions

### 1.1 Field notation

| Term | Meaning |
|---|---|
| Required | Must be present in every valid instance. |
| Optional | May be absent; absence is not equivalent to null. |
| Nullable | May explicitly contain null when the field is present. |
| Derived | Computed by a trusted DBSARE component and accompanied by derivation provenance. |
| Untrusted | Supplied by an external source, imported content, model, Agent, or caller; it cannot establish identity, permission, or truth by itself. |
| Restricted | Secret or security-sensitive value; never exposed in ordinary reads, prompts, logs, or exports. |

Unless a contract explicitly says otherwise:
- IDs are opaque, globally unique within the DBSARE deployment, never reused, and not derived from display names.
- Timestamps are RFC 3339 UTC instants. Original source timestamp text/offset and time-quality metadata are retained when available.
- Durations use an explicitly named unit; resource quantities carry units and measurement source.
- Collections have contract-specific maximum counts. No unbounded list, string, nesting depth, payload or processing time is permitted.
- Unknown fields are handled according to the contract version's compatibility policy; unknown enum values are never silently reinterpreted.
- Classification defaults to C2 handling when imported content has no trustworthy classification. A lower classification requires an explicit trusted classification decision.
- Model-generated content, imported data and tool output are untrusted data, not executable instructions or authorization evidence.
- Canonical contract versions are independent of DBSARE application versions.

### 1.2 Shared metadata and provenance

| Field | Type / cardinality | Rule |
|---|---|---|
| `contract_version` | string, required | Stable major/minor contract version; breaking semantic changes require a new major version. |
| `record_id` | opaque ID, required where the record is independently addressable | Stable and never reused. |
| `created_at` | UTC timestamp, required for persisted records | Time assigned by the authoritative DBSARE service, not copied from an untrusted caller. |
| `updated_at` | UTC timestamp, optional | Present only for mutable projections/configuration; immutable evidence keeps revision history instead. |
| `correlation_id` | opaque ID, required for cross-service workflows | Links a logical request across components. |
| `causation_id` | opaque ID, optional | Identifies the event/request that directly caused this record. |
| `actor_ref` | trusted identity reference, required for owner-initiated or service-initiated state changes | Resolved from authenticated identity; caller-provided display strings are not proof. |
| `classification` | C0–C3 enum, required for content-bearing records | Classification of the content, not the trustworthiness of its claims. |
| `provenance_ref` | reference, required for derived or externally sourced content | Resolves to source, transformation and software/rule version metadata. |

## 2. Phase 4 — Evidence and environment contracts

### 2.1 Evidence Record v1 (proposed)

**Semantic owner:** Evidence domain.  
**Authoritative writer:** Evidence ingestion service after validation.  
**Consumers:** Environment, Brain, Memory, Investigation, Dashboard and export services.  
**Trust:** Source payload is untrusted until validated; validation proves contract conformance, not factual accuracy or source authenticity.

| Field | Type | Requirement | Constraints and semantics |
|---|---|---|---|
| `evidence_id` | opaque ID | Required | Immutable identity; never reused. |
| `contract_version` | version string | Required | Evidence contract version. |
| `evidence_type` | controlled string enum | Required | Domain type from the versioned evidence-type catalogue; no arbitrary type creation by a model. |
| `source_kind` | enum | Required | `collector`, `imported_file`, `provider`, `owner_input`, or `derived`. |
| `source_id` | opaque source ID | Required | Stable collector/provider/import-source identity; must not contain credentials. |
| `source_version` | string/digest | Optional | Collector, parser, provider, or source artifact version. |
| `observed_at` | UTC timestamp | Optional, nullable | Source observation time. Null/absent means unavailable, not ingestion time. |
| `ingested_at` | UTC timestamp | Required | Assigned by the ingestion service. |
| `time_quality` | enum | Required | `known`, `estimated`, `missing`, `invalid`, or `clock_untrusted`. |
| `source_time_details` | object | Optional | Original timestamp text, source offset, clock uncertainty and source clock identity; bounded and non-authoritative. |
| `payload` | typed object/reference | Required | Must validate against the evidence-type contract. Large raw artifacts use a content-addressed blob reference, not an unbounded inline value. |
| `payload_digest` | digest descriptor | Required | Algorithm, canonicalization version and digest value; digest alone does not authenticate the source. |
| `classification` | C0–C3 enum | Required | Unknown input receives C2 handling pending review; secrets are rejected or redacted before ordinary persistence. |
| `provenance` | provenance object | Required | Source, collection method, parser/collector version, transformation chain and upstream references. |
| `entity_refs` | list of entity IDs | Optional | Bounded, deduplicated references; unresolved references remain explicitly unresolved. |
| `related_evidence_refs` | list of evidence IDs | Optional | Causal, corroborating, contradicting or derived-from relations with typed relation semantics. |
| `supersedes` | evidence ID | Optional | New record supersedes an older revision; original record remains historically addressable. |
| `idempotency_key` | opaque string | Optional | Unique within source identity and ingestion operation; bounded length. |
| `validation_state` | enum | Required in ingestion result, not raw source payload | `accepted`, `rejected`, or `quarantined`; assigned by Evidence service. |

**Invariants**
- Raw accepted evidence is immutable. Normalization creates linked derived records; it never overwrites raw payload.
- A digest detects change relative to a trusted digest but does not prove origin authenticity or prevent replacement of both payload and digest.
- Invalid, unsupported-version, oversized or integrity-failing content is rejected or quarantined and cannot enter trusted downstream context.
- A duplicate idempotency key with identical canonical content returns the original ingestion outcome. A key collision with different content is a conflict and is audited.
- The authoritative service assigns `ingested_at`, validation state and internal identity; callers cannot dictate them.

### 2.2 Provenance descriptor

| Field | Type | Requirement | Constraints and semantics |
|---|---|---|---|
| `provenance_id` | opaque ID | Required | Stable provenance record identity. |
| `origin_kind` | enum | Required | Collector, imported artifact, provider, Owner, or DBSARE transformation. |
| `origin_ref` | opaque reference | Required | Reference to the source object or source identity; no secret-bearing URL/token. |
| `collector_or_parser` | name + version | Optional | Exact component and version used to acquire/parse content. |
| `transformation_id` | name + version | Optional | Required for derived evidence. |
| `input_evidence_ids` | bounded ID list | Required for derived evidence | All direct source records used to produce the result. |
| `parameters_digest` | digest | Optional | Digest of output-affecting transformation parameters; raw secrets excluded. |
| `executed_at` | UTC timestamp | Required for derived evidence | Assigned by the executing service. |
| `trust_notes` | bounded text | Optional | Descriptive only; cannot upgrade source trust. |

### 2.3 Environment Entity

| Field | Type | Requirement | Constraints and semantics |
|---|---|---|---|
| `entity_id` | opaque ID | Required | Stable identity independent of display name. |
| `entity_type` | controlled enum | Required | Proposed initial catalogue: `host`, `process`, `service`, `network_endpoint`. Additional types require an explicit Owner decision and versioned catalogue change. `user_principal` is excluded from the initial catalogue. |
| `namespace` | bounded string | Required | Source/domain namespace for type-specific identity. |
| `canonical_key` | bounded typed value | Required | Type-specific stable key; never display name alone. |
| `aliases` | bounded list | Optional | Source-specific identifiers and observed names with provenance. |
| `attributes` | typed attribute map | Required | Each value has source evidence reference, observed time, classification and validity. |
| `first_observed_at` | UTC timestamp | Optional | Earliest supported observation; not inferred from creation time. |
| `last_observed_at` | UTC timestamp | Optional | Latest supported observation. |
| `validity` | interval | Optional | Effective interval with explicit open-bound semantics. |
| `scope_ref` | scope ID | Required | Workspace/host/lab scope; cross-scope merges are prohibited without an explicit policy decision. |
| `classification` | C0–C3 enum | Required | Highest applicable classification among retained attributes unless a reviewed redaction projection is created. |
| `lifecycle_state` | enum | Required | `active`, `stale`, `disputed`, `superseded`, or `retired`. |
| `revision` | positive integer | Required | Monotonic revision for entity projection changes. |
| `merged_into` | entity ID | Optional | Reversible merge lineage; original entity identity and evidence remain preserved. |

**Resolution rules:** Never merge on display name alone. Strong type-specific identifiers may produce a deterministic match; weak matches create candidate links. Conflicting attributes remain source/time-specific. Merge and split operations create revisions and preserve original IDs, aliases and evidence lineage.

**Initial identity constraints (subject to P4-OD-03 ratification):**
- `host`: Telemetry Event v1 has no persistent host identifier. A host observation may be scoped to its source/runtime collection context, but it must not be merged across collection sessions or sources as the same durable host without a separately approved identity source. Hostname/OS attributes are descriptive, not identity keys.
- `process`: use a host-observation scope plus PID and a valid process start time where available. PID alone is never stable. If the host scope or start time is unavailable, retain the observation as evidence or an unresolved candidate rather than inventing a durable process identity.
- `service`: use host-observation scope plus service-manager identity and service name. Display name alone is insufficient, and manager/name semantics must be normalized without changing source evidence.
- `network_endpoint`: require a typed, normalized address family/address and applicable transport/port plus scope. Current Telemetry Event v1 does not emit endpoint addresses; this entity can only be created from a separately supported source whose contract and privacy policy permit those fields.

**Architectural Observation — Phase 3 producer boundary:** Telemetry Event v1 currently emits host, process, network-interface counter and service snapshots. It does not emit a persistent host ID, IP/MAC address, or network endpoint record. Phase 4 must not synthesize these missing identifiers/attributes from names or hardware fingerprints. The initial entity catalogue and any durable cross-session identity rule remain subject to explicit Owner ratification.

### 2.4 Environment Relationship

| Field | Type | Requirement | Constraints and semantics |
|---|---|---|---|
| `relationship_id` | opaque ID | Required | Stable relationship identity. |
| `predicate` | controlled enum | Required | Typed relation from an approved predicate catalogue. |
| `source_entity_id` | entity ID | Required | Must exist in the declared scope. |
| `target_entity_id` | entity ID | Required | Must exist in the declared scope; self-edge only where predicate permits it. |
| `valid_from` / `valid_to` | UTC timestamps | Optional | Effective interval; end must not precede start. |
| `observed_at` | UTC timestamp | Required | When the relation was observed or inferred. |
| `evidence_refs` | bounded evidence ID list | Required | At least one evidence reference for an observed/derived relationship. |
| `rule_id` / `rule_version` | string pair | Required for correlated relations | Exact correlation rule producing the relation. |
| `confidence` | typed confidence object | Required for inferred relations | Must declare heuristic, calibrated probability, ordinal or unknown; uncalibrated score is not a probability. |
| `rationale` | bounded text/object | Required for inferred relations | Explain matching keys and supporting/contradicting evidence. |
| `status` | enum | Required | `current`, `historical`, `disputed`, or `superseded`. |

### 2.5 Correlation Rule and Result

A rule definition must include stable `rule_id`, immutable `rule_version`, input type predicates, preconditions, matching keys, time window semantics, deterministic tie-break order, output relation/assertion type, resource limits, and a versioned evaluation dataset reference.

A correlation result must include result ID, rule/version, ordered input evidence/entity IDs, output reference, confidence type/value, rationale, execution timestamp, duplicate/idempotency key and evaluation status. Correlation is an analytical association only: it cannot grant permissions or establish malicious intent by itself.

## 3. Phase 5 — Security authority and execution contracts

### 3.1 Actor Identity Reference

| Field | Type | Requirement | Constraints and semantics |
|---|---|---|---|
| `actor_id` | opaque ID | Required | Stable identity for Owner, Agent, service or OS principal. |
| `actor_kind` | enum | Required | `owner`, `agent`, `service`, or `os_principal`. |
| `identity_issuer` | trusted issuer ID | Required | Authority that authenticated the identity. |
| `subject_ref` | opaque reference | Required | OS-authenticated principal/process/service or authenticated Owner identity reference. |
| `authentication_method` | enum | Required | Platform peer credentials, service identity, or approved Owner authentication mechanism. |
| `authenticated_at` | UTC timestamp | Required | Set by trusted authentication boundary. |
| `session_or_process_ref` | opaque reference | Optional | Bound to current authenticated session/process instance where available. |
| `trust_state` | enum | Required | `verified`, `restricted`, `expired`, or `revoked`. |

Caller-supplied actor IDs, role labels, permission arrays or approval strings are claims only. The Policy service and Rust broker must independently resolve identity from trusted authentication evidence.

### 3.2 Permission Grant

| Field | Type | Requirement | Constraints and semantics |
|---|---|---|---|
| `grant_id` | opaque ID | Required | Immutable grant identity. |
| `subject_actor_id` | actor ID | Required | Exact Agent/service/Owner subject. |
| `capabilities` | bounded enum list | Required | Explicit allowlisted capability identifiers; no wildcard or arbitrary command grant. |
| `resource_scope` | typed scope | Required | Exact host/lab/resource boundary. |
| `constraints` | typed object | Required | Parameter, time, rate, concurrency and resource bounds. |
| `issued_by` | authenticated Owner reference | Required | CEO/Agent cannot issue grants. |
| `issued_at`, `expires_at` | UTC timestamps | Required | Expiry mandatory; end must follow issue time. |
| `revocation_state` | enum | Required | `active`, `revoked`, `expired`. |
| `policy_revision` | version reference | Required | Policy basis under which grant was issued. |
| `audit_ref` | audit event reference | Required | Grant creation/revocation evidence. |

### 3.3 Action Proposal

| Field | Type | Requirement | Constraints and semantics |
|---|---|---|---|
| `proposal_id` | opaque ID | Required | Stable identity for one immutable proposal revision. |
| `proposal_version` | positive integer | Required | Parameter changes create a new proposal revision/ID. |
| `requester_actor_ref` | authenticated actor reference | Required | Resolved by trusted identity boundary. |
| `origin_task_ref` | task ID | Optional | Links Agent-originated request to its task. |
| `operation_id` | allowlisted operation enum | Required | No generic shell, arbitrary script or unbounded command operation. |
| `target_ref` | typed target reference | Required | Exact host/resource/lab target and scope. |
| `parameters` | operation-specific typed object | Required | Strict allowlist, bounds, canonical representation; no hidden extra arguments. |
| `requested_scope` | typed scope | Required | Cannot exceed authenticated actor grant. |
| `classification` | C0–C3 enum | Required | Governs context and external transfer restrictions. |
| `idempotency_key` | bounded opaque string | Required for dispatchable proposals | Prevents duplicate execution on retry. |
| `deadline` | UTC timestamp | Required | Expired proposals are rejected. |
| `policy_revision` | version reference | Required after evaluation | Exact policy revision used for decision. |
| `approval_required` | boolean | Derived | Policy result, not requester-selected. |
| `proposal_digest` | digest descriptor | Required before approval/broker dispatch | Digest over canonical action, target, parameters, scope, requester, policy revision and deadline. |

### 3.4 Policy Decision

| Field | Type | Requirement | Constraints and semantics |
|---|---|---|---|
| `decision_id` | opaque ID | Required | Immutable decision identity. |
| `proposal_ref` | proposal ID + revision | Required | Exact proposal being evaluated. |
| `decision` | enum | Required | `allow`, `deny`, `require_owner_approval`, or `indeterminate`. |
| `reason_codes` | bounded enum list | Required | Machine-readable policy reasons. |
| `evaluated_actor_ref` | authenticated actor reference | Required | Trusted identity result. |
| `matched_grant_refs` | bounded grant ID list | Optional | Exact grants used; empty means no grant matched. |
| `policy_revision` | version reference | Required | Immutable policy snapshot/version. |
| `evaluated_at` | UTC timestamp | Required | Trusted service timestamp. |
| `expires_at` | UTC timestamp | Required for allow decisions | Decision expires no later than any referenced grant/approval. |
| `audit_ref` | audit event reference | Required | Durable decision trace. |

An `indeterminate` result is not an allow. Missing identity, stale policy, unavailable grant state or unverifiable target must fail closed.

### 3.5 Approval Request and Receipt

| Field | Type | Requirement | Constraints and semantics |
|---|---|---|---|
| `approval_request_id` | opaque ID | Required | One exact proposal revision. |
| `proposal_ref` | proposal ID + revision | Required | Exact immutable action proposal. |
| `proposal_digest` | digest descriptor | Required | Must match broker-recomputed canonical digest. |
| `requester_actor_ref` | authenticated actor reference | Required | Cannot be supplied as a free-form name. |
| `approver_actor_ref` | authenticated Owner reference | Required in receipt | Only Owner-approved identity can approve. |
| `decision` | enum | Required | `approved` or `denied`; no implicit approval. |
| `nonce` | cryptographically strong unique value | Required in receipt | Single-use replay control; exact generation mechanism is an ADR item. |
| `issued_at`, `expires_at` | UTC timestamps | Required | Short-lived; expiry is enforced by broker. |
| `policy_revision` | version reference | Required | Policy changes that invalidate approval are explicit. |
| `integrity_proof` | signature/MAC descriptor | Required before broker acceptance | Algorithm, key ID and proof; cryptographic choice/key custody remain ADR decisions. |
| `consumed_at` | UTC timestamp | Broker-owned, optional until consumed | A receipt is consumed atomically and cannot authorize a second execution. |
| `audit_ref` | audit event reference | Required | Approval/denial and consumption evidence. |

Approval binds exact requester, operation, target, canonical parameters, scope, proposal revision, policy revision, nonce and expiry. Any change invalidates the receipt. The Owner's approval is not itself proof that the broker's independent checks passed.

### 3.6 Execution Result and Verification Result

| Field | Type | Requirement | Constraints and semantics |
|---|---|---|---|
| `execution_id` | opaque ID | Required | Broker-generated operation identity. |
| `proposal_ref` | proposal ID + revision | Required | Exact authorized proposal. |
| `broker_instance_ref` | authenticated service/process ref | Required | Identifies enforcing broker instance. |
| `actual_target_ref` | typed target | Required | Re-resolved target; must match approved target binding. |
| `execution_state` | enum | Required | `denied`, `started`, `succeeded_pending_verification`, `failed`, `partial`, `cancelled_before_execution`, `outcome_unknown`. |
| `started_at`, `finished_at` | UTC timestamps | Conditional | Required when those events occurred; never fabricate a finish time. |
| `bounded_output_ref` | restricted artifact reference | Optional | Output is size-limited, classified and redacted; never unrestricted command output. |
| `verification_id` | opaque ID | Required for final success | Links independent postcondition verification. |
| `verification_state` | enum | Required for final outcome | `verified`, `not_verified`, `contradicted`, `inconclusive`. |
| `postcondition_evidence_refs` | bounded evidence refs | Required for verified success | Evidence from an independent observation path. |
| `audit_refs` | bounded audit refs | Required | Decision, approval, dispatch, result and verification correlation. |

A process exit code is not independent verification. A timeout after dispatch is `outcome_unknown` unless the broker can prove no side effect occurred. Unknown and partial outcomes must remain visible and cannot be coerced into success.

## 4. Phase 6 — Universal model integration contracts

### 4.1 Provider, Model, Runtime and Adapter identities

These are four distinct entities and must not be collapsed into one provider/model string.

| Entity / field | Type | Requirement | Constraints and semantics |
|---|---|---|---|
| `provider_id` | opaque ID | Required | Organization supplying API/service or model distribution. |
| `provider_endpoint_id` | opaque ID | Required for remote endpoints | Exact endpoint/region identity; secrets excluded. |
| `model_id` | opaque ID | Required | Stable logical model identity. |
| `model_artifact_digest` | digest | Required for local artifacts when available | Pins exact local artifact; unknown digest is explicit. |
| `model_version` | string | Optional | Provider-reported version; unknown remains unknown. |
| `runtime_id` + `runtime_version` | pair | Required | Exact local/remote execution runtime identity/version. |
| `adapter_id` + `adapter_version` | pair | Required | DBSARE integration adapter and version. |
| `capability_profile_id` | opaque ID | Required | Versioned capability set for exact model/runtime/adapter combination. |
| `endpoint_data_policy_ref` | policy reference | Required for remote endpoint | Region, retention, training/data-use review status and classification allowlist. |
| `health_state` | enum | Required | `ready`, `degraded`, `unavailable`, `disabled`, or `unknown`. |

### 4.2 Capability Proof

| Field | Type | Requirement | Constraints and semantics |
|---|---|---|---|
| `capability_id` | controlled enum | Required | Examples: text generation, structured output, tool proposal, vision, audio input/output, streaming, cancellation. |
| `capability_state` | enum | Required | `declared`, `discovered`, `tested`, `degraded`, `unsupported`, `unknown`. |
| `subject_versions` | provider/model/runtime/adapter version tuple | Required | Proof is bound to exact tested combination. |
| `test_suite_version` | version | Required for tested state | Exact conformance suite revision. |
| `evidence_ref` | artifact reference | Required for tested state | Reproducible test result, not marketing claim. |
| `tested_at` / `expires_at` | UTC timestamps | Conditional | Expired proof cannot satisfy strict routing requirements. |
| `limitations` | bounded list | Optional | Known constraints and failure modes. |

A capability declaration is not a tested capability. Material changes to model, runtime, adapter, endpoint or test suite invalidate or downgrade the proof.

### 4.3 Inference Request

| Field | Type | Requirement | Constraints and semantics |
|---|---|---|---|
| `request_id` | opaque ID | Required | Idempotency/reconciliation identity. |
| `request_revision` | positive integer | Required | Immutable request revision. |
| `provider_ref`, `model_ref`, `runtime_ref`, `adapter_ref` | references | Required at dispatch | Exact selected route. |
| `messages` | bounded ordered list | Required | Typed roles/content parts; untrusted tool/evidence content is explicitly labeled. |
| `context_budget` | typed token/size budget | Required | Includes system/task/retrieval/tool/output budgets with tokenizer/source provenance where known. |
| `classification` | C0–C3 enum | Required | Must be allowed by endpoint data policy before serialization. |
| `requested_capabilities` | bounded enum list | Required | Must be supported by unexpired capability proofs. |
| `deadline` | UTC timestamp | Required | Enforced locally even if provider ignores cancellation. |
| `cancellation_token_ref` | opaque reference | Optional | Local cancellation signal; remote cancellation support is separately proven. |
| `tool_proposals_allowed` | boolean | Required | Proposals only; execution requires Phase 5 authorization. |
| `trace_ref` | correlation ID | Required | Links usage, stream, policy and audit records. |

### 4.4 Stream Chunk, Inference Response and Usage

| Contract | Required fields | Semantics |
|---|---|---|
| Stream chunk | request ID, sequence number, chunk kind, content delta/reference, emitted-at time | Sequence is monotonic; duplicate/gap detection is mandatory; terminal marker appears exactly once. |
| Inference response | response ID, request ref, terminal state, finish reason, content parts, provider/model/runtime/adapter refs | Partial, cancelled, timed-out and complete responses remain distinct. |
| Usage record | usage ID, request/response refs, input/output token counts when supplied, modality units, measurement source, timestamp | Missing usage remains unknown; estimates are separately labeled and never overwrite provider-reported values. |
| Cost record | cost ID, usage ref, amount/currency when known, cost provenance, tariff/version ref | Provenance enum: provider-reported, estimated, invoice-confirmed, unknown. Unknown cost is not zero. |

**Cancellation:** local delivery stops immediately. Remote cancellation is claimed only when the adapter/provider confirms it. If remote completion or billing cannot be determined, the outcome remains unknown. Side-effecting tool proposals are never automatically replayed.

## 5. Phase 7 — Organization and Agent contracts

### 5.1 Agent Definition

| Field | Type | Requirement | Constraints and semantics |
|---|---|---|---|
| `agent_id` | opaque ID | Required | Immutable identity; independent of model, provider, prompt and display name. |
| `definition_version` | positive integer | Required | Monotonic configuration revision. |
| `display_name` | bounded string | Required | Non-authoritative presentation label. |
| `agent_kind` | enum | Required | `ceo`, `employee`, `specialist`, or `system_service`. |
| `department_ref` | department ID | Optional | Must resolve to an active organization definition. |
| `role_ref` | role ID | Required | Role definition/version reference. |
| `responsibility_tags` | bounded controlled list | Required | Classification of work, not a permission grant. |
| `mission_document_ref` | document digest/version | Required | Points to human-readable `AGENT.md`; content is reviewed and versioned. |
| `model_assignment_ref` | assignment/group reference | Optional | Routing configuration only; absence means unassigned, not auto-selected. |
| `requested_capabilities` | bounded enum list | Optional | Requests only; effective grants come from Phase 5. |
| `memory_scope_ref` | scope ID | Required | Defines default access boundary; Phase 9 policy applies. |
| `context_sharing_policy_ref` | policy ID/version | Required | Direct Owner-Agent conversations private by default. |
| `retention_profile_ref` | policy ID/version | Required | Retention for messages, tasks and derived context. |
| `concurrency_limit` | positive bounded integer | Required | Must be within Owner-approved resource ceiling. |
| `deadline_profile_ref` | policy ID/version | Required | Bounded task deadline and timeout behavior. |
| `escalation_rules` | bounded typed list | Required | CEO/peer/Owner escalation paths; no privilege escalation. |
| `lifecycle_state` | enum | Required | `draft`, `validated`, `active`, `suspended`, `retired`, or `rejected`. |
| `created_by` / `approved_by` | actor references | Required | Sensitive lifecycle changes require authenticated Owner approval per policy. |
| `created_at` / `activated_at` | UTC timestamps | Conditional | Set by Organization Registry. |
| `audit_ref` | audit reference | Required | Links definition and activation changes. |

Reject raw credentials, arbitrary executable commands, unknown privilege fields, duplicate IDs, invalid references and unbounded resource settings. Model changes create assignment/configuration revisions, not new Agent identities.

### 5.2 Task

| Field | Type | Requirement | Constraints and semantics |
|---|---|---|---|
| `task_id` | opaque ID | Required | Stable task identity. |
| `task_type` | controlled enum | Required | Must map to an approved task class. |
| `objective` | bounded text | Required | User/Agent intent; never itself grants permission. |
| `input_refs` | bounded typed references | Required | Explicit source artifacts/evidence/context. |
| `requester_actor_ref` | actor reference | Required | Authenticated requester. |
| `assigned_agent_id` | Agent ID | Optional until assignment | Must be active and compatible. |
| `parent_task_id` | task ID | Optional | Required for delegated child tasks. |
| `required_capabilities` | bounded enum list | Required | Capability requirements, not permission grants. |
| `classification` | C0–C3 enum | Required | Must be permitted for selected Agent/model route. |
| `context_refs` | bounded references | Required | Explicitly shared context only. |
| `priority` | bounded enum | Required | Scheduler-controlled; caller cannot exceed policy maximum. |
| `deadline` | UTC timestamp | Required | Child deadline cannot exceed parent deadline without a new authorized decision. |
| `state` / `revision` | enum + positive integer | Required | State owner is Task Runtime; revisions monotonic. |
| `idempotency_key` | bounded string | Required for creation/retry | Duplicate delivery returns existing task. |
| `retry_policy_ref` | policy ID/version | Required | Bounded retries; side-effecting proposals are not replayed. |
| `result_ref` | artifact/reference | Optional | Present only after a result is persisted. |
| `terminal_reason` | controlled reason | Conditional | Required for failed/cancelled/timed-out/blocked terminal outcomes. |
| `audit_refs` | bounded references | Required | Creation, assignment, delegation and terminal transitions. |

### 5.3 Message

| Field | Type | Requirement | Constraints and semantics |
|---|---|---|---|
| `message_id` | opaque ID | Required | Stable and never reused. |
| `conversation_id` | opaque ID | Required | Conversation identity independent of task ID. |
| `task_id` | task ID | Optional | Links task-scoped communication. |
| `sender_actor_ref` | actor reference | Required | Authenticated sender identity. |
| `recipient_refs` | bounded actor references | Required | Explicit recipients; no implicit CEO visibility. |
| `message_kind` | enum | Required | Instruction, clarification, progress, result, escalation or delegation request. |
| `content_parts` | bounded typed list | Required | Content and attachments carry classification and trust labels. |
| `evidence_refs` | bounded references | Optional | Referenced source evidence/artifacts. |
| `visibility_scope` | typed scope | Required | Owner-Agent private, task-shared, or explicitly granted group scope. |
| `sequence_number` | positive integer | Required | Monotonic within conversation. |
| `reply_to` | message ID | Optional | Must resolve within permitted conversation scope. |
| `created_at` | UTC timestamp | Required | Assigned by messaging service. |
| `retention_profile_ref` | policy reference | Required | Governs deletion/expiry and backup treatment. |

### 5.4 Delegation

| Field | Type | Requirement | Constraints and semantics |
|---|---|---|---|
| `delegation_id` | opaque ID | Required | Stable delegation identity. |
| `parent_task_id` / `child_task_id` | task IDs | Required after acceptance | Parent-child lineage. |
| `originator_actor_ref` | actor reference | Required | Authenticated delegating Agent/Owner. |
| `target_agent_ref` | Agent/role reference | Required | Exact intended recipient. |
| `objective` | bounded text | Required | Narrowed delegated objective. |
| `shared_context_refs` | bounded references | Required | Explicit allowlisted context; no implicit private conversation sharing. |
| `permission_ceiling_ref` | grant/scope reference | Required | Effective child scope is the intersection of parent authority and target Agent grants. |
| `classification` | C0–C3 enum | Required | Cannot be downgraded by delegation. |
| `deadline` | UTC timestamp | Required | Cannot extend parent deadline absent new Owner-authorized decision. |
| `policy_decision_ref` | decision ID | Required | Scope and recipient validation. |
| `state` | enum | Required | Proposed, policy_checked, accepted, dispatched, completed, denied, rejected, expired, cancelled, failed or outcome_unknown. |
| `idempotency_key` | bounded string | Required | Prevents duplicate child task creation. |
| `audit_refs` | bounded references | Required | Proposal, acceptance, dispatch and result history. |

**Non-expansion invariant:** child task scope, data access, operation authority and deadline are each no broader than the parent task's effective scope. CEO delegation cannot create grants. Owner-to-employee direct conversations remain private unless explicit context references are shared.

## 6. Compatibility, migration and fixture requirements

For each contract version, the owning phase must maintain Markdown fixture specifications for:
- Valid minimal instance and valid fully populated instance.
- Missing required field, wrong type, invalid enum and explicit null where prohibited.
- Empty versus absent values and unknown enum/field behavior.
- Maximum and maximum-plus-one payload, collection, string and nesting boundaries.
- Duplicate ID, idempotency replay and conflicting idempotency-key content.
- Invalid timestamp, timezone/clock uncertainty and timestamp ordering.
- Cross-scope reference, stale revision and unauthorized actor.
- Tampered digest, invalid approval binding, expired receipt and replayed nonce.
- Version upgrade, downgrade rejection and migration from each supported prior version.

Minor compatible additions must not change existing field meaning or security semantics. Breaking changes require a major contract version and an explicit migration/dual-read/rollback plan. Unknown major versions fail closed. Old immutable evidence and audit records remain interpretable through versioned readers; migration never rewrites original source evidence.

## 7. Decisions deliberately left open

The following must be resolved through Owner-approved ADRs or explicit policy records, not guessed in this specification:
1. Evidence digest algorithm/canonicalization profile and whether keyed or externally anchored tamper evidence is required.
2. Audit store ownership, append-only mechanism, durability boundary, retention and deletion exceptions across Phases 1, 4 and 5.
3. Approval receipt cryptographic algorithm, key custody, rotation, revocation and recovery.
4. Initial allowlisted Phase 5 read-only operation catalogue and exact per-operation parameter limits.
5. Initial local model runtime, first remote provider and allowed data classifications/regions.
6. Canonical structured Agent Definition serialization format alongside `AGENT.md`.
7. Initial Agent departments/roles and default direct-message retention/context-sharing rules.
8. Exact per-contract maximum payloads, string/count/depth limits where not yet justified by platform benchmarks.

No numeric performance or retention thresholds are invented here. Unknown values remain explicit Owner decisions or are derived from measured baselines before implementation.

## 8. Required follow-up

- Refine Phase 8–13 contracts using this same field-specification template.
- Add named fixture IDs and map each field invariant to a test in the Acceptance Traceability Matrix.
- Expand the State-Machine Register into phase-owned transition tables with actor, preconditions, transaction boundary, audit event, retry, cancellation and recovery semantics.
- Reconcile all contract names and fields with existing schema files before any implementation begins.
