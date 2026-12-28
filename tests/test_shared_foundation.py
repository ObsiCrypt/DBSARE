import json
import logging

import pytest

from dbsare.config import Config, default_data_dir
from dbsare.errors import DBSAREError, ErrorCode
from dbsare.identifiers import (
    correlation_scope,
    current_correlation_id,
    is_valid_id,
    new_id,
    require_id,
)
from dbsare.logging import JSONFormatter
from dbsare.service import DBSAREService, Lifecycle


def test_id_and_correlation():
    value = new_id()
    assert is_valid_id(value) and require_id(value) == value
    with correlation_scope(value):
        assert current_correlation_id() == value
    assert current_correlation_id() is None
    with pytest.raises(ValueError):
        require_id("invalid")


def test_config_precedence_and_fail_closed(tmp_path, monkeypatch):
    monkeypatch.setenv("DBSARE_DATA_DIR", str(tmp_path / "env"))
    assert Config.from_env(data_dir=str(tmp_path / "explicit")).data_dir == str(
        tmp_path / "explicit"
    )
    with pytest.raises(DBSAREError):
        Config.from_env(mode="active")
    with pytest.raises(DBSAREError):
        Config(data_dir="relative")


def test_xdg_data_dir(tmp_path, monkeypatch):
    monkeypatch.setattr("dbsare.config.platform.system", lambda: "Linux")
    assert default_data_dir({"XDG_DATA_HOME": str(tmp_path)}) == tmp_path / "dbsare"


def test_log_redaction():
    record = logging.LogRecord("unit", logging.INFO, "", 0, "event", (), None)
    record.fields = {"api_token": "must-not-leak", "status": "ok"}
    output = JSONFormatter().format(record)
    assert json.loads(output)["fields"]["api_token"] == "[REDACTED]"
    assert "must-not-leak" not in output

    record.msg = "authorization=Bearer abc123 password=hunter2 api_key=secret-value"
    message_output = JSONFormatter().format(record)
    assert "abc123" not in message_output
    assert "hunter2" not in message_output
    assert "secret-value" not in message_output


def test_error_envelope_matches_shared_fixture():
    from pathlib import Path

    fixture = json.loads(
        (Path(__file__).parent / "fixtures/contracts/error_v1.json").read_text(
            encoding="utf-8"
        )
    )
    error = DBSAREError(
        ErrorCode.VALIDATION,
        'invalid "value"\\path\n',
        retryable=True,
    )
    assert error.as_dict() == fixture
    assert json.dumps(error.as_dict(), ensure_ascii=False, separators=(",", ":")) == (
        Path(__file__).parent / "fixtures/contracts/error_v1.json"
    ).read_text(encoding="utf-8").strip()


def test_error_envelope_rejects_invalid_fields():
    with pytest.raises(ValueError):
        DBSAREError(ErrorCode.VALIDATION, "")
    with pytest.raises(ValueError):
        DBSAREError(ErrorCode.VALIDATION, "x" * 1025)
    with pytest.raises(TypeError):
        DBSAREError(ErrorCode.VALIDATION, "valid", retryable=1)


def test_service_lifecycle_and_rollback():
    calls = []
    service = DBSAREService()
    service.add_hook(lambda: calls.append("start"), lambda: calls.append("stop"))
    service.start()
    service.start()
    assert service.state.lifecycle is Lifecycle.RUNNING
    service.stop()
    service.stop()
    assert calls == ["start", "stop"]

    broken = DBSAREService()
    broken.add_hook(lambda: calls.append("started"), lambda: calls.append("rollback"))

    def fail():
        raise RuntimeError("failed")

    broken.add_hook(fail, lambda: calls.append("must-not-stop"))
    with pytest.raises(RuntimeError):
        broken.start()
    assert calls[-2:] == ["started", "rollback"]
    assert "must-not-stop" not in calls
    assert broken.state.lifecycle is Lifecycle.FAILED


def test_service_retries_failed_rollback_without_stopping_unstarted_hooks():
    calls = []
    should_fail = True

    def stop():
        nonlocal should_fail
        calls.append("stop")
        if should_fail:
            should_fail = False
            raise RuntimeError("temporary shutdown failure")

    service = DBSAREService()
    service.add_hook(lambda: calls.append("start"), stop)
    service.start()
    with pytest.raises(RuntimeError):
        service.stop()
    assert service.state.lifecycle is Lifecycle.FAILED
    service.stop()
    assert service.state.lifecycle is Lifecycle.STOPPED
    assert calls == ["start", "stop", "stop"]


def test_core_audit_uses_shared_correlation_id():
    from dbsare.core import DBSARECore

    core = DBSARECore()
    evidence = core.ingest_evidence("fixture", "alert", {"message": "correlated"})
    event = core.audit[-1]
    assert event.target == evidence.id
    assert is_valid_id(event.correlation_id)
    assert event.as_dict()["schema_version"] == 1


def test_core_investigation_uses_shared_identifier():
    from dbsare.core import DBSARECore

    core = DBSARECore()
    evidence = core.ingest_evidence("fixture", "alert", {"message": "investigate"})
    investigation, _, _ = core.investigate("sample hypothesis", [evidence.id])
    assert is_valid_id(investigation.id)
    assert core.audit[-1].event == "investigation_created"
    assert core.audit[-1].correlation_id is not None

def test_shared_schemas_validate_python_envelopes():
    from pathlib import Path

    from jsonschema import Draft202012Validator, FormatChecker

    from dbsare.audit import AuditEvent
    from dbsare.health import report

    root = Path(__file__).parents[1]
    schema_dir = root / "schemas" / "v1"

    cases = [
        ("error.schema.json", DBSAREError(ErrorCode.VALIDATION, "invalid").as_dict()),
        ("health.schema.json", report()),
        ("audit-event.schema.json", AuditEvent.create("core", "test", "target", "accepted").as_dict()),
    ]
    for schema_name, payload in cases:
        schema = json.loads((schema_dir / schema_name).read_text(encoding="utf-8"))
        Draft202012Validator.check_schema(schema)
        Draft202012Validator(schema, format_checker=FormatChecker()).validate(payload)


def test_shared_schema_rejects_invalid_error_version():
    from pathlib import Path

    from jsonschema import Draft202012Validator
    from jsonschema.exceptions import ValidationError

    schema = json.loads(
        (Path(__file__).parents[1] / "schemas/v1/error.schema.json").read_text(
            encoding="utf-8"
        )
    )
    with pytest.raises(ValidationError):
        Draft202012Validator(schema).validate(
            {
                "schema": "dbsare.error",
                "schema_version": 99,
                "code": "validation_error",
                "message": "invalid",
                "retryable": False,
            }
        )

def test_audit_event_matches_shared_fixture():
    from pathlib import Path
    from dbsare.audit import AuditEvent

    fixture_path = Path(__file__).parent / "fixtures/contracts/audit_event_v1.json"
    fixture_text = fixture_path.read_text(encoding="utf-8").strip()
    fixture = json.loads(fixture_text)
    event = AuditEvent(
        actor="core",
        event="evidence_ingested",
        target="evidence-123",
        result="accepted",
        timestamp="2026-12-25T00:00:00+00:00",
        correlation_id="123e4567-e89b-42d3-a456-426614174000",
    )
    assert event.as_dict() == fixture
    assert json.dumps(event.as_dict(), ensure_ascii=False, separators=(",", ":")) == fixture_text

def test_core_lifecycle_and_store_ownership():
    from dbsare.core import DBSARECore

    class StoreProbe:
        def __init__(self):
            self.closed = 0

        def close(self):
            self.closed += 1

    external_store = StoreProbe()
    core = DBSARECore(store=external_store)
    core.start()
    core.start()
    assert core.service.state.lifecycle is Lifecycle.RUNNING
    core.stop()
    core.stop()
    assert core.service.state.lifecycle is Lifecycle.STOPPED
    assert external_store.closed == 0

    owned_store = StoreProbe()
    owned_core = DBSARECore(store=owned_store, owns_store=True)
    owned_core.start()
    owned_core.stop()
    assert owned_store.closed == 1
    with pytest.raises(RuntimeError):
        owned_core.start()

    with pytest.raises(ValueError):
        DBSARECore(owns_store=True)

def test_audit_event_rejects_invalid_timestamp_and_identifier():
    from dbsare.audit import AuditEvent

    with pytest.raises(ValueError):
        AuditEvent("core", "event", "target", "ok", "not-a-timestamp")
    with pytest.raises(ValueError):
        AuditEvent(
            "core",
            "event",
            "target",
            "ok",
            "2026-12-25T00:00:00+00:00",
            "123e4567-e89b-12d3-a456-426614174000",
        )

def test_windows_data_directory_uses_localappdata(tmp_path, monkeypatch):
    monkeypatch.setattr("dbsare.config.platform.system", lambda: "Windows")
    assert default_data_dir({"LOCALAPPDATA": str(tmp_path)}) == tmp_path / "DBSARE"


def test_config_rejects_unknown_overrides(tmp_path):
    from dbsare.errors import DBSAREError

    with pytest.raises(DBSAREError):
        Config.from_env(data_dir=str(tmp_path), unknown_security_option="enabled")

def test_config_accepts_optional_absolute_rust_runtime(monkeypatch, tmp_path):
    runtime = tmp_path / "bin" / "dbsare-runtime"
    monkeypatch.setenv("DBSARE_RUST_RUNTIME", str(runtime))
    config = Config.from_env()
    assert config.rust_runtime_executable == str(runtime)


def test_config_rejects_relative_rust_runtime(tmp_path):
    from dbsare.errors import DBSAREError

    with pytest.raises(DBSAREError, match="absolute executable path"):
        Config(
            data_dir=str(tmp_path),
            rust_runtime_executable="relative/runtime",
        )

def test_core_runtime_start_failure_rolls_back_owned_store(tmp_path):
    from dbsare.core import DBSARECore

    class StoreProbe:
        def __init__(self):
            self.closed = 0

        def close(self):
            self.closed += 1

    store = StoreProbe()
    config = Config(
        data_dir=str(tmp_path / "dbsare-data"),
        rust_runtime_executable=str(tmp_path / "missing-runtime"),
    )
    core = DBSARECore(config=config, store=store, owns_store=True)

    with pytest.raises(FileNotFoundError):
        core.start()
    assert store.closed == 1
    assert core.service.state.lifecycle is Lifecycle.FAILED

    core.stop()
    assert core.service.state.lifecycle is Lifecycle.STOPPED

def test_rust_runtime_supervisor_rejects_excess_inflight_requests(monkeypatch):
    import threading

    import dbsare.ipc.supervisor as supervisor_module
    from dbsare.ipc import RustRuntimeSupervisor

    entered = threading.Event()
    release = threading.Event()

    class FakeProcess:
        pid = 1234

        @staticmethod
        def poll():
            return None

    class FakeClient:
        def __init__(self, address, timeout, expected_peer_pid):
            assert address == "test-address"
            assert expected_peer_pid == 1234

        def __enter__(self):
            return self

        def __exit__(self, exc_type, exc, traceback):
            return None

        @staticmethod
        def request(envelope):
            entered.set()
            release.wait(timeout=2)
            return {"message_type": "health_response"}

    monkeypatch.setattr(supervisor_module, "LocalIpcClient", FakeClient)
    supervisor = RustRuntimeSupervisor()
    supervisor.process = FakeProcess()
    supervisor.address = "test-address"

    worker = threading.Thread(
        target=lambda: supervisor.request("health_request", {})
    )
    worker.start()
    assert entered.wait(timeout=2)

    with pytest.raises(TimeoutError, match="capacity is full"):
        supervisor.request("health_request", {})

    release.set()
    worker.join(timeout=2)
    assert not worker.is_alive()
