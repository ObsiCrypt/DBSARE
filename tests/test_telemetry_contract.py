import json
from pathlib import Path

from jsonschema import Draft202012Validator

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
