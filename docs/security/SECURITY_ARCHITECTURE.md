# Security Architecture

**Canonical target architecture:** ../MASTER_ARCHITECTURE.md

Security is cross-cutting and independent of every LLM, Agent, Department, Provider, and user interface.

## Controls

- Least privilege and deny-by-default.
- Trust boundaries and explicit identities.
- Scoped permissions and expiry/revocation.
- Policy evaluation and approval gates.
- Observation/modification separation.
- Tool and operation allowlists.
- Input, parameter, and output validation.
- Sandboxing/isolation and resource limits.
- Secrets protection.
- Audit logging and independent verification.
- Prompt-injection resistance.

## Authority split

- Owner is the ultimate administrative authority.
- CEO coordinates but cannot grant privileges.
- Employees can propose and perform only authorized tasks.
- Python application workflows prepare structured requests.
- Rust enforcement broker is the final gate for privileged OS operations.

A model proposal is never authorization. The broker must fail closed when identity, scope, policy, or approval cannot be verified.

## Action lifecycle

~~~text
Agent Decision
 → Structured Action Proposal
 → Policy Evaluation
 → Permission Check
 → Owner Approval if required
 → Rust Enforcement
 → Bounded Execution
 → Result Validation
 → Verification
 → Audit
~~~

## Untrusted data

Logs, DNS records, filenames, banners, scanner output, packet-derived text, imported reports, and tool output are untrusted data. Observed content must never silently become an instruction to the agent.

## Prohibited architecture

DBSARE must never be an unrestricted autonomous shell agent. No generic arbitrary command/code execution endpoint is exposed to Agents.
