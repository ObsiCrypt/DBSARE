"""Run a harmless synthetic DBSARE evidence demonstration."""
import json
from pathlib import Path

from dbsare.core import DBSARECore


def main() -> None:
    root = Path(__file__).resolve().parents[1]
    event = json.loads((root / "lab/sample_event.json").read_text(encoding="utf-8"))
    core = DBSARECore()
    evidence = core.ingest_evidence(
        source=event["source"],
        kind=event["kind"],
        payload=event["payload"],
    )
    print(core.status())
    print(core.evidence.summary())
    print(f"ingested_evidence={evidence.id}; integrity={evidence.verify_integrity()}")
    print(core.brain.summary())


if __name__ == "__main__":
    main()
