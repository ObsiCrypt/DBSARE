import os
import subprocess
import uuid
from pathlib import Path

import pytest

from dbsare.ipc import LocalIpcClient

FIXTURE = {
    "schema": "dbsare.ipc-envelope",
    "schema_version": 1,
    "message_id": "123e4567-e89b-42d3-a456-426614174000",
    "correlation_id": "123e4567-e89b-42d3-a456-426614174001",
    "message_type": "health_request",
    "payload": {"request": "status"},
}


@pytest.mark.skipif(
    not os.environ.get("DBSARE_IPC_ECHO_SERVER"),
    reason="Rust IPC integration binary is only provided by the integration workflow",
)
def test_rust_python_local_ipc_round_trip(tmp_path):
    binary = os.environ["DBSARE_IPC_ECHO_SERVER"]
    if os.name == "nt":
        address = f"dbsare-integration-{os.getpid()}-{uuid.uuid4().hex}"
    else:
        runtime_dir = tmp_path / "runtime"
        runtime_dir.mkdir(mode=0o700)
        os.chmod(runtime_dir, 0o700)
        address = str(runtime_dir / "ipc.sock")

    process = subprocess.Popen(
        [binary, address],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    try:
        ready = process.stdout.readline().strip()
        assert ready == "READY", process.stderr.read()
        request = dict(FIXTURE, message_id=str(uuid.uuid4()), correlation_id=str(uuid.uuid4()))
        with LocalIpcClient(
            address,
            timeout=5.0,
            expected_peer_pid=process.pid,
        ) as client:
            response = client.request(request)
            assert client.peer_pid == process.pid
        assert response["schema"] == "dbsare.ipc-envelope"
        assert response["schema_version"] == 1
        assert response["message_id"] == request["message_id"]
        assert response["correlation_id"] == request["correlation_id"]
        assert response["message_type"] == "health_response"
        assert response["payload"] == {"status": "ok"}
        assert process.wait(timeout=5) == 0
    finally:
        if process.poll() is None:
            process.kill()
            process.wait(timeout=5)
