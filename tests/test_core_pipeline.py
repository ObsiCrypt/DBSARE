from dbsare.core import DBSARECore


def test_core_ingest_normalize_and_correlate():
    core = DBSARECore()
    host = core.ingest_evidence("fixture", "host", {"ip": "192.0.2.20"})
    core.ingest_evidence("fixture", "service", {"host_id": "192.0.2.20", "name": "ssh"})
    assert core.evidence.get(host.id) is host
    assert "service:192.0.2.20:ssh" in core.brain.entities
    correlations = core.correlate_evidence()
    assert any(x.relation == "belongs_to" for x in correlations)
    assert ("service:192.0.2.20:ssh", "belongs_to", "192.0.2.20") in core.brain.relationships


def test_core_investigation_is_planned_without_execution():
    core = DBSARECore()
    evidence = core.ingest_evidence("fixture", "alert", {"message": "sample"})
    investigation, steps, record = core.investigate("sample hypothesis", [evidence.id])
    assert investigation.hypotheses == ["sample hypothesis"]
    assert record.evidence_ids == [evidence.id]
    assert all(not step.requires_authorization for step in steps)


def test_core_investigation_rejects_unknown_evidence():
    import pytest
    core = DBSARECore()
    with pytest.raises(ValueError, match="unknown evidence"):
        core.investigate("unsupported hypothesis", ["missing-evidence"])


def test_core_persists_evidence_when_store_is_configured(tmp_path):
    from dbsare.storage import SQLiteStore

    store = SQLiteStore(str(tmp_path / "core.sqlite3"))
    core = DBSARECore(store=store)
    evidence = core.ingest_evidence("fixture", "alert", {"message": "persist me"})
    stored = store.get_evidence(evidence.id)
    assert stored is not None
    assert stored["payload"] == {"message": "persist me"}
    store.close()
