"""Versioned security audit event model, distinct from diagnostic logs."""
from dataclasses import dataclass
from datetime import datetime, timezone

from .identifiers import current_correlation_id, is_valid_id


@dataclass(frozen=True)
class AuditEvent:
    actor: str
    event: str
    target: str
    result: str
    timestamp: str
    correlation_id: str | None = None
    schema_version: int = 1

    def __post_init__(self) -> None:
        bounds = {
            "actor": (self.actor, 256),
            "event": (self.event, 256),
            "target": (self.target, 1024),
            "result": (self.result, 256),
            "timestamp": (self.timestamp, 64),
        }
        for field, (value, maximum) in bounds.items():
            if not isinstance(value, str) or not 1 <= len(value) <= maximum:
                raise ValueError(f"audit {field} must contain 1..={maximum} characters")
        try:
            parsed = datetime.fromisoformat(
                self.timestamp[:-1] + "+00:00" if self.timestamp.endswith("Z") else self.timestamp
            )
        except ValueError as exc:
            raise ValueError("audit timestamp must be RFC3339") from exc
        if parsed.tzinfo is None or parsed.utcoffset() is None:
            raise ValueError("audit timestamp must include a timezone")
        if self.correlation_id is not None and not is_valid_id(self.correlation_id):
            raise ValueError("correlation_id must be a canonical UUIDv4")
        if self.schema_version != 1:
            raise ValueError("unsupported audit schema version")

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
