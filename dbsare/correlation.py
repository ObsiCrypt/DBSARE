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
    """Create deterministic relationships from Evidence contract records."""

    @staticmethod
    def _payload(record: dict[str, Any]) -> dict[str, Any]:
        value = record.get("payload", {})
        return value if isinstance(value, dict) else {}

    @classmethod
    def _entity_id(cls, record: dict[str, Any]) -> str | None:
        payload = cls._payload(record)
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
        record_ids = {str(record.get("id")) for record in records if record.get("id")}

        for record in records:
            payload = self._payload(record)
            if record.get("kind") == "host":
                entity_id = self._entity_id(record)
                for alias in (payload.get("id"), payload.get("ip"), record.get("id")):
                    if alias and entity_id:
                        host_entities[str(alias)] = entity_id

        for record in records:
            payload = self._payload(record)
            kind = record.get("kind")
            service_id = self._entity_id(record)
            host_ref = payload.get("host_id", record.get("host_id"))
            if kind == "service" and host_ref is not None:
                host_id = host_entities.get(str(host_ref))
                if host_id and service_id and service_id != host_id:
                    item = Correlation(service_id, "belongs_to", host_id, "service references a known host")
                    key = (item.left_id, item.relation, item.right_id)
                    if key not in seen:
                        results.append(item)
                        seen.add(key)
            elif kind is None and host_ref is not None:
                # Compatibility for older normalized records and direct unit fixtures.
                left_id = str(record.get("id") or "")
                right_id = str(host_ref)
                if left_id and right_id in record_ids:
                    item = Correlation(left_id, "belongs_to", right_id, "explicit host_id reference")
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
