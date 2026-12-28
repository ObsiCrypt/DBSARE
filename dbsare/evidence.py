"""Evidence collection boundary, normalization hooks, and integrity primitives."""
from copy import deepcopy
from dataclasses import dataclass, field
from datetime import datetime, timezone
import hashlib
import json
import uuid
from typing import Any


@dataclass
class Evidence:
    source: str
    kind: str
    payload: dict[str, Any]
    id: str = field(default_factory=lambda: str(uuid.uuid4()))
    observed_at: str = field(default_factory=lambda: datetime.now(timezone.utc).isoformat())
    sha256: str = ""

    def __post_init__(self) -> None:
        if not isinstance(self.source, str) or not self.source.strip():
            raise ValueError("evidence source is required")
        if not isinstance(self.kind, str) or not self.kind.strip():
            raise ValueError("evidence kind is required")
        if not isinstance(self.payload, dict):
            raise TypeError("evidence payload must be a dictionary")
        self.payload = deepcopy(self.payload)
        calculated = self.calculate_hash()
        if self.sha256 and self.sha256 != calculated:
            raise ValueError("evidence integrity verification failed during construction")
        self.sha256 = calculated

    def canonical_payload(self) -> str:
        return json.dumps(self.payload, sort_keys=True, separators=(",", ":"), ensure_ascii=False, allow_nan=False)

    def calculate_hash(self) -> str:
        raw = f"{self.source}|{self.kind}|{self.id}|{self.observed_at}|{self.canonical_payload()}".encode("utf-8")
        return hashlib.sha256(raw).hexdigest()

    def verify_integrity(self) -> bool:
        try:
            return self.calculate_hash() == self.sha256
        except (TypeError, ValueError):
            return False

    def as_dict(self) -> dict[str, Any]:
        if not self.verify_integrity():
            raise ValueError(f"evidence integrity check failed: {self.id}")
        return {
            "id": self.id, "source": self.source, "kind": self.kind,
            "observed_at": self.observed_at, "payload": deepcopy(self.payload),
            "sha256": self.sha256,
        }


class EvidencePipeline:
    def __init__(self) -> None:
        self.items: list[Evidence] = []

    def ingest(self, source: str, kind: str, payload: dict[str, Any]) -> Evidence:
        item = Evidence(source=source, kind=kind, payload=payload)
        self.items.append(item)
        return item

    def get(self, evidence_id: str) -> Evidence | None:
        item = next((entry for entry in self.items if entry.id == evidence_id), None)
        if item is not None and not item.verify_integrity():
            raise ValueError(f"evidence integrity check failed: {evidence_id}")
        return item

    def by_kind(self, kind: str) -> list[Evidence]:
        matches = [item for item in self.items if item.kind == kind]
        if any(not item.verify_integrity() for item in matches):
            raise ValueError("evidence integrity check failed")
        return matches

    def export(self) -> list[dict[str, Any]]:
        return [item.as_dict() for item in self.items]

    def summary(self) -> str:
        return f"evidence_items={len(self.items)}"
