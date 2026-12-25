import pytest

from dbsare.brain import Brain, Entity
from dbsare.evidence import EvidencePipeline
from dbsare.investigation import InvestigationEngine
from dbsare.memory import Memory, MemoryEntry
from dbsare.policy import ActionRequest, PolicyEngine
from dbsare.storage import SQLiteStore


def test_brain_relationship():
    b = Brain()
    b.upsert(Entity("h1", "host"))
    b.upsert(Entity("s1", "service"))
    b.relate("h1", "runs", "s1")
    b.relate("h1", "runs", "s1")
    assert len(b.relationships) == 1
    assert b.neighbors("h1", "runs")[0].id == "s1"


def test_brain_rejects_unknown_endpoint():
    b = Brain()
    b.upsert(Entity("h1", "host"))
    with pytest.raises(KeyError):
        b.relate("h1", "runs", "missing")


def test_evidence_integrity_and_lookup():
    p = EvidencePipeline()
    e = p.ingest("test", "observation", {"value": 1})
    assert len(e.sha256) == 64
    assert e.verify_integrity()
    assert p.get(e.id) is e
    assert p.by_kind("observation") == [e]
    assert p.export()[0]["sha256"] == e.sha256


def test_evidence_mutation_is_detected():
    p = EvidencePipeline()
    e = p.ingest("test", "observation", {"value": 1})
    e.payload["value"] = 2
    assert not e.verify_integrity()
    with pytest.raises(ValueError, match="integrity"):
        p.export()


def test_evidence_copies_input_and_export_payload():
    source = {"nested": {"value": 1}}
    e = EvidencePipeline().ingest("test", "observation", source)
    source["nested"]["value"] = 9
    exported = e.as_dict()
    exported["payload"]["nested"]["value"] = 8
    assert e.payload["nested"]["value"] == 1
    assert e.verify_integrity()


def test_investigation_transitions():
    i = InvestigationEngine()
    i.create("inv-1")
    i.transition("inv-1", "collecting")
    i.transition("inv-1", "analyzing")
    assert i.active["inv-1"].state == "analyzing"


def test_investigation_rejects_skipped_transition():
    i = InvestigationEngine()
    i.create("inv-1")
    with pytest.raises(ValueError, match="transition"):
        i.transition("inv-1", "reported")


def test_modifying_action_denied_by_default():
    policy = PolicyEngine()
    assert not policy.authorize(ActionRequest("change", "local", modifying=True))
    assert policy.authorize(ActionRequest("observe", "local", modifying=False))


def test_modifying_action_requires_permission_scope_and_approval():
    policy = PolicyEngine()
    request = ActionRequest(
        "isolate", "host-1", modifying=True, actor="owner",
        permissions=("isolate",), resource_scope="host:host-1",
    )
    assert not policy.authorize(request)
    approved = ActionRequest(
        "isolate", "host-1", modifying=True, actor="owner",
        permissions=("isolate",), resource_scope="host:host-1",
        approval_id="approval-123",
    )
    assert policy.authorize(approved)


def test_memory_sqlite_round_trip(tmp_path):
    db = SQLiteStore(str(tmp_path / "dbsare.sqlite3"))
    memory = Memory(db)
    memory.retain(MemoryEntry("k1", "v1", "knowledge"))
    assert memory.get("k1") == MemoryEntry("k1", "v1", "knowledge")
    db.close()


def test_storage_evidence_round_trip(tmp_path):
    db = SQLiteStore(str(tmp_path / "dbsare.sqlite3"))
    evidence = EvidencePipeline().ingest("test", "observation", {"value": 2})
    db.put_evidence(evidence)
    assert db.get_evidence(evidence.id)["sha256"] == evidence.sha256
    db.close()


def test_storage_rejects_modified_evidence(tmp_path):
    db = SQLiteStore(str(tmp_path / "dbsare.sqlite3"))
    evidence = EvidencePipeline().ingest("test", "observation", {"value": 2})
    evidence.payload["value"] = 3
    with pytest.raises(ValueError, match="invalid or modified"):
        db.put_evidence(evidence)
    db.close()
