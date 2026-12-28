import json
from pathlib import Path

from jsonschema import Draft202012Validator
import pytest

ROOT = Path(__file__).resolve().parents[1]
SCHEMA = json.loads((ROOT / "schemas/v1/telemetry-event.schema.json").read_text(encoding="utf-8"))
FIXTURE = ROOT / "tests/fixtures/contracts/telemetry_host_v1.json"


def test_telemetry_host_fixture_matches_v1_schema():
    event = json.loads(FIXTURE.read_text(encoding="utf-8"))
    Draft202012Validator.check_schema(SCHEMA)
    Draft202012Validator(SCHEMA).validate(event)


def test_telemetry_schema_rejects_invalid_event_id():
    event = json.loads(FIXTURE.read_text(encoding="utf-8"))
    event["event_id"] = "not-a-uuid"
    errors = list(Draft202012Validator(SCHEMA).iter_errors(event))
    assert any(error.json_path == "$.event_id" for error in errors)


def test_telemetry_schema_rejects_unknown_fields():
    event = json.loads(FIXTURE.read_text(encoding="utf-8"))
    event["untrusted_extra"] = "must not be silently accepted"
    errors = list(Draft202012Validator(SCHEMA).iter_errors(event))
    assert any(error.json_path == "$" for error in errors)


def test_telemetry_schema_rejects_sensitive_process_fields():
    event = json.loads(FIXTURE.read_text(encoding="utf-8"))
    event["event_type"] = "process.snapshot"
    event["payload"] = {
        "pid": 42,
        "parent_pid": None,
        "name": "sample",
        "status": "Run",
        "cpu_usage_percent": None,
        "memory_bytes": 1024,
        "start_time_unix_seconds": 0,
        "command_line": "unexpected",
    }
    errors = list(Draft202012Validator(SCHEMA).iter_errors(event))
    assert any("command_line" in error.message for error in errors)


def test_python_telemetry_batch_validator_accepts_shared_fixture():
    from dbsare.telemetry import validate_telemetry_batch

    event = json.loads(FIXTURE.read_text(encoding="utf-8"))
    batch = {
        "observed_at_unix_ms": event["observed_at_unix_ms"],
        "events": [event],
        "truncated": False,
    }
    assert validate_telemetry_batch(batch) == [event]


def test_python_telemetry_batch_validator_rejects_mismatched_correlation():
    from dbsare.telemetry import TelemetryValidationError, validate_telemetry_batch

    event = json.loads(FIXTURE.read_text(encoding="utf-8"))
    event["correlation_id"] = "123e4567-e89b-42d3-a456-426614174000"
    batch = {
        "observed_at_unix_ms": event["observed_at_unix_ms"],
        "events": [event],
        "truncated": False,
    }
    with pytest.raises(TelemetryValidationError, match="correlation_id"):
        validate_telemetry_batch(
            batch,
            expected_correlation_id="123e4567-e89b-42d3-a456-426614174001",
        )


def test_python_telemetry_validator_rejects_unknown_process_fields():
    from dbsare.telemetry import TelemetryValidationError, validate_telemetry_event

    event = {
        "schema": "dbsare.telemetry-event",
        "schema_version": 1,
        "event_id": "123e4567-e89b-42d3-a456-426614174000",
        "correlation_id": None,
        "observed_at_unix_ms": 1798228800000,
        "platform": "windows",
        "event_type": "process.snapshot",
        "collector": {"name": "dbsare.sysinfo", "version": "0.1.0", "method": "sysinfo"},
        "sensitivity": "internal",
        "payload": {
            "pid": 42,
            "parent_pid": None,
            "name": "sample",
            "status": "Run",
            "cpu_usage_percent": None,
            "memory_bytes": 1024,
            "start_time_unix_seconds": 0,
            "command_line": "must-not-be-collected",
        },
    }
    with pytest.raises(TelemetryValidationError, match="payload fields"):
        validate_telemetry_event(event)


def test_telemetry_schema_rejects_network_address_metadata():
    event = json.loads(FIXTURE.read_text(encoding="utf-8"))
    event["event_type"] = "network_interface.snapshot"
    event["payload"] = {
        "interface_name": "ifindex-7",
        "bytes_received_total": 100,
        "bytes_transmitted_total": 200,
        "bytes_received_delta": 10,
        "bytes_transmitted_delta": 20,
        "mac_address": "00:11:22:33:44:55",
    }
    errors = list(Draft202012Validator(SCHEMA).iter_errors(event))
    assert any("mac_address" in error.message for error in errors)


def test_all_shared_telemetry_fixtures_match_v1_schema():
    for fixture_name in (
        "telemetry_host_v1.json",
        "telemetry_process_v1.json",
        "telemetry_network_v1.json",
    ):
        event = json.loads(
            (ROOT / "tests/fixtures/contracts" / fixture_name).read_text(encoding="utf-8")
        )
        Draft202012Validator(SCHEMA).validate(event)


def test_python_telemetry_validator_rejects_oversized_batches():
    from dbsare.telemetry import MAX_BATCH_BYTES, TelemetryValidationError, validate_telemetry_batch

    event = json.loads(FIXTURE.read_text(encoding="utf-8"))
    event["event_id"] = "x" * (MAX_BATCH_BYTES + 1)
    batch = {
        "observed_at_unix_ms": event["observed_at_unix_ms"],
        "events": [event],
        "truncated": False,
    }
    with pytest.raises(TelemetryValidationError, match="byte budget"):
        validate_telemetry_batch(batch)
