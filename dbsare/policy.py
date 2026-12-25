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
    """Evaluate the local request envelope; not a replacement for Rust enforcement."""

    def authorize(self, request: ActionRequest) -> bool:
        if not request.action or not request.action.strip():
            return False
        if not request.target or not request.target.strip():
            return False
        if not request.actor or not request.actor.strip():
            return False
        if not request.modifying:
            return True
        return (
            request.action in request.permissions
            and bool(request.resource_scope and request.resource_scope.strip())
            and bool(request.approval_id and request.approval_id.strip())
        )
