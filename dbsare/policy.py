"""Fail-closed permission boundary for authorized actions."""
from dataclasses import dataclass


@dataclass(frozen=True)
class ActionRequest:
    action: str
    target: str
    modifying: bool = False
    actor: str = "unknown"
    permissions: tuple[str, ...] = ()
    resource_scope: str | None = None
    approval_id: str | None = None


class PolicyEngine:
    """Read-only request gate; modifying authorization is not implemented.

    Request-supplied permission strings and approval IDs are untrusted claims.
    Until a trusted identity/approval verifier and the Rust enforcement broker
    exist, this foundation must deny every modifying action.
    """

    def authorize(self, request: ActionRequest) -> bool:
        if not request.action or not request.action.strip():
            return False
        if not request.target or not request.target.strip():
            return False
        if not request.actor or not request.actor.strip() or request.actor == "unknown":
            return False
        if request.modifying:
            return False
        return True
