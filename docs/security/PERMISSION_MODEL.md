# Permission Model

**Canonical target architecture:** ../MASTER_ARCHITECTURE.md

## Principle

No action is authorized merely because an LLM or Agent proposed it. Policy enforcement is independent of model output.

## Permission dimensions

- Actor identity: Owner, CEO, employee, service.
- Action/tool and operation.
- Target asset and resource scope.
- Read versus modify.
- Platform and environment.
- Time window, expiry, and revocation.
- Rate, CPU, memory, and execution limits.
- Data sensitivity.
- Approval requirements.

## Conceptual flow

~~~text
Action Proposal
 → Identity Validation
 → Policy Evaluation
 → Scope Check
 → Approval if required
 → Rust Enforcement Broker
 → Bounded Execution
 → Verification
 → Audit
~~~

## Delegation

Delegated work receives only explicitly delegated scopes. A child task cannot gain permissions absent from the parent grant. CEO status does not override policy.

## Enforcement requirements

- Deny by default.
- Explicit tool and operation allowlists.
- No arbitrary shell.
- Validate parameters and target.
- Expiring, revocable grants.
- Approval bound to exact action, target, and scope.
- Fail closed on missing policy or approval.
- Audit decisions and execution outcomes.
