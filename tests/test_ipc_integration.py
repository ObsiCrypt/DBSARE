import os
import uuid

import pytest

from dbsare.ipc import RustRuntimeSupervisor


@pytest.mark.skipif(
    not os.environ.get("DBSARE_IPC_RUNTIME"),
    reason="Rust IPC runtime is only built by the cross-language integration workflow",
)
def test_rust_python_runtime_health_and_graceful_shutdown(tmp_path):
    binary = os.environ["DBSARE_IPC_RUNTIME"]
    if os.name == "nt":
        address = f"dbsare-integration-{os.getpid()}-{uuid.uuid4().hex}"
        runtime_dir = None
    else:
        runtime_dir = tmp_path / "dbsare-runtime"
        runtime_dir.mkdir(mode=0o700)
        os.chmod(runtime_dir, 0o700)
        address = str(runtime_dir / "ipc.sock")

    supervisor = RustRuntimeSupervisor(
        startup_timeout=10.0,
        request_timeout=5.0,
        shutdown_timeout=5.0,
    )
    pid = supervisor.start(binary, address, runtime_dir=runtime_dir)
    assert supervisor.is_running
    assert pid > 0

    response = supervisor.health()
    assert response["message_type"] == "health_response"
    assert response["payload"] == {"status": "ok"}

    exit_code = supervisor.stop()
    assert exit_code == 0
    assert not supervisor.is_running

@pytest.mark.skipif(
    not os.environ.get("DBSARE_IPC_RUNTIME"),
    reason="Rust IPC runtime is only built by the cross-language integration workflow",
)
def test_dbsare_core_manages_rust_runtime_lifecycle(tmp_path):
    from dbsare.config import Config
    from dbsare.core import DBSARECore

    core = DBSARECore(
        config=Config(
            data_dir=str(tmp_path / "dbsare-data"),
            rust_runtime_executable=os.environ["DBSARE_IPC_RUNTIME"],
        )
    )
    core.start()
    core.start()
    assert core.service.state.lifecycle.value == "running"
    assert "rust_runtime=running" in core.status()

    response = core.rust_health()
    assert response["message_type"] == "health_response"
    assert response["payload"] == {"status": "ok"}
    assert response["correlation_id"] == core.audit[-1].correlation_id

    runtime_log = tmp_path / "dbsare-data" / "logs" / "rust-runtime.log"
    try:
        telemetry = core.collect_telemetry()
    except Exception as error:
        diagnostics = runtime_log.read_text(encoding="utf-8", errors="replace") if runtime_log.exists() else "runtime log unavailable"
        raise AssertionError(f"telemetry IPC failed: {diagnostics}") from error
    assert telemetry
    assert telemetry[0].kind == "host.snapshot"
    assert telemetry[0].payload["schema"] == "dbsare.telemetry-event"
    assert all(item.source == "dbsare.telemetry" for item in telemetry)

    core.stop()
    core.stop()
    assert core.service.state.lifecycle.value == "stopped"
    assert "rust_runtime=stopped" in core.status()
    assert [event.event for event in core.audit if event.event.startswith("rust_runtime_")] == [
        "rust_runtime_started",
        "rust_runtime_health_checked",
        "rust_runtime_stopped",
    ]
