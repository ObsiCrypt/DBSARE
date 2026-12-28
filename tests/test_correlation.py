from dbsare.correlation import CorrelationEngine


def test_same_host_correlation_is_deterministic():
    records = [
        {"id": "a", "host": "h1"},
        {"id": "b", "host": "h1"},
        {"id": "c", "host": "h2"},
    ]
    result = CorrelationEngine().correlate(records)
    assert [(x.left_id, x.relation, x.right_id) for x in result] == [("a", "same_host", "b")]


def test_explicit_host_reference():
    records = [{"id": "h1"}, {"id": "s1", "host_id": "h1"}]
    result = CorrelationEngine().correlate(records)
    assert ("s1", "belongs_to", "h1") in [(x.left_id, x.relation, x.right_id) for x in result]


def test_evidence_contract_nested_payload_correlation():
    records = [
        {"id": "e-host", "kind": "host", "payload": {"ip": "192.0.2.20"}},
        {"id": "e-service", "kind": "service", "payload": {"host_id": "192.0.2.20", "name": "ssh"}},
    ]
    result = CorrelationEngine().correlate(records)
    assert ("service:192.0.2.20:ssh", "belongs_to", "192.0.2.20") in [
        (x.left_id, x.relation, x.right_id) for x in result
    ]
