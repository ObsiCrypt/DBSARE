# Model Groups and Assignments

**Status:** Proposed

## 1. Data model

A Model Group is an eligibility pool, not a new model. It contains references to registered models and a policy describing where each may be used.

Suggested fields:
- group_id, name, description, enabled;
- member model IDs;
- primary/fallback order or routing weights;
- allowed task classes;
- required capabilities;
- privacy/data handling class;
- context, concurrency, and resource constraints;
- token/cost budgets;
- health and availability requirements.

## 2. Assignment targets

Assignments may target an Agent, role, department, task class, or system service. Precedence must be deterministic and visible: explicit Owner assignment, role assignment, department default, then system default. Deny constraints always override selection.

## 3. Modes

Manual, Group, Automatic, and Hybrid assignment are supported as distinct configuration strategies. Automatic selection never expands beyond Owner-approved providers, models, data classes, and budget limits.

## 4. Single-model behavior

When only one model is available, assign it to CEO. CEO handles all supported work using task-specific workflows and the permissions of the active operation. The system must not pretend that multiple independent models exist.

If role-specific Agent definitions are configured, they may use the same underlying model only when the Owner enables shared-model execution. They remain distinct Agent identities but share a bounded inference resource. Single-Model mode may instead keep only CEO active.

## 5. Resource-aware scheduling

Use queue limits, per-model concurrency, request priorities, timeouts, cancellation, memory/VRAM estimates, lazy loading, unload policies, and admission control. Never start local model work if it would exceed configured resource limits.

## 6. Auditing

Every assignment change records previous/new value, actor, timestamp, reason, and effective scope. Routing decisions record eligible candidates and the selected model without logging secrets or private chain-of-thought.
