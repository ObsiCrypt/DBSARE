import os
import uuid

import pytest

from dbsare.ipc import RustRuntimeSupervisor


@pytest.mark.skipif(
    not os.environ.get("DBSARE_IPC_ECHO_SERVER"),
    reason="Rust IPC runtime is only built by the cross-language integration workflow",
)
def test_rust_python_runtime_health_and_graceful_shutdown(tmp_path):
    binary = os.environ["DBSARE_IPC_ECHO_SERVER"]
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
