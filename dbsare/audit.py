"""Versioned security audit event model, distinct from diagnostic logs."""
from dataclasses import dataclass
from datetime import datetime, timezone

from .identifiers import current_correlation_id


@dataclass(frozen=True)
class AuditEvent:
    actor: str
    event: str
    target: str
    result: str
    timestamp: str
    correlation_id: str | None = None
    schema_version: int = 1

    @classmethod
    def create(cls, actor: str, event: str, target: str, result: str) -> "AuditEvent":
        values = (actor, event, target, result)
        if any(not isinstance(value, str) or not value.strip() for value in values):
            raise ValueError("audit actor, event, target, and result are required")
        return cls(
            actor=actor,
            event=event,
            target=target,
            result=result,
            timestamp=datetime.now(timezone.utc).isoformat(),
            correlation_id=current_correlation_id(),
        )

    def as_dict(self) -> dict:
        return {
            "schema": "dbsare.audit-event",
            "schema_version": self.schema_version,
            "actor": self.actor,
            "event": self.event,
            "target": self.target,
            "result": self.result,
            "timestamp": self.timestamp,
            "correlation_id": self.correlation_id,
        }
