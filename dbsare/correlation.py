"""Deterministic correlation of normalized evidence records."""
from dataclasses import dataclass
from typing import Any


@dataclass(frozen=True)
class Correlation:
    left_id: str
    relation: str
    right_id: str
    reason: str


class CorrelationEngine:
    """Create deterministic relationships using the shared Evidence contract.

    Evidence metadata lives at the record level; source-specific fields live in
    payload. Correlation reads both without mutating either.
    """

    @staticmethod
    def _payload(record: dict[str, Any]) -> dict[str, Any]:
        value = record.get("payload", {})
        return value if isinstance(value, dict) else {}

    @staticmethod
    def _entity_id(record: dict[str, Any]) -> str | None:
        payload = CorrelationEngine._payload(record)
        kind = record.get("kind")
        if kind == "host":
            return str(payload.get("id") or payload.get("ip") or record.get("id") or "") or None
        if kind == "service":
            return str(payload.get("id") or f"service:{payload.get('host_id', 'unknown')}:{payload.get('name', 'unknown')}")
        return str(payload.get("id") or record.get("id") or "") or None

    def correlate(self, records: list[dict[str, Any]]) -> list[Correlation]:
        results: list[Correlation] = []
        seen: set[tuple[str, str, str]] = set()
        host_entities: dict[str, str] = {}

        for record in records:
            if record.get("kind") != "host":
                continue
            payload = self._payload(record)
            entity_id = self._entity_id(record)
            if not entity_id:
                continue
            for alias in (payload.get("id"), payload.get("ip"), record.get("id")):
                if alias:
                    host_entities[str(alias)] = entity_id

        for record in records:
            if record.get("kind") != "service":
                continue
            payload = self._payload(record)
            service_id = self._entity_id(record)
            host_ref = payload.get("host_id")
            host_id = host_entities.get(str(host_ref)) if host_ref is not None else None
            if not service_id or not host_id or service_id == host_id:
                continue
            item = Correlation(service_id, "belongs_to", host_id, "service payload references a known host")
            key = (item.left_id, item.relation, item.right_id)
            if key not in seen:
                results.append(item)
                seen.add(key)

        by_host: dict[str, str] = {}
        for record in records:
            payload = self._payload(record)
            host_ref = payload.get("host_id") or payload.get("host") or record.get("host")
            entity_id = self._entity_id(record)
            if not host_ref or not entity_id:
                continue
            previous = by_host.get(str(host_ref))
            if previous and previous != entity_id:
                item = Correlation(previous, "same_host", entity_id, "matching host identifier")
                key = (item.left_id, item.relation, item.right_id)
                if key not in seen:
                    results.append(item)
                    seen.add(key)
            else:
                by_host[str(host_ref)] = entity_id
        return results
