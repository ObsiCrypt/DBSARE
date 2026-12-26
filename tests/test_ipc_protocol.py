import json
import struct
from io import BytesIO
from pathlib import Path

import pytest
from jsonschema import Draft202012Validator

from dbsare.ipc import (
    IpcProtocolError,
    create_envelope,
    encode_frame,
    read_frame,
    validate_envelope,
)


FIXTURE = json.loads(
    (Path(__file__).parent / "fixtures/contracts/ipc_health_request_v1.json").read_text(
        encoding="utf-8"
    )
)


class MemoryConnection:
    def __init__(self, data=b""):
        self.data = bytearray(data)
        self.sent = bytearray()

    def recv(self, size):
        chunk = bytes(self.data[:size])
        del self.data[:size]
        return chunk

    def sendall(self, payload):
        self.sent.extend(payload)


def test_python_ipc_fixture_validates_against_schema():
    schema = json.loads(
        (Path(__file__).parents[1] / "schemas/v1/ipc-envelope.schema.json").read_text(
            encoding="utf-8"
        )
    )
    Draft202012Validator.check_schema(schema)
    Draft202012Validator(schema).validate(FIXTURE)
    validate_envelope(FIXTURE)


def test_python_ipc_frame_matches_shared_fixture():
    encoded = encode_frame(FIXTURE)
    assert encoded[:4] == struct.pack(">I", len(encoded) - 4)
    connection = MemoryConnection(encoded)
    assert read_frame(connection) == FIXTURE


def test_python_ipc_rejects_unsupported_version_and_bad_ids():
    invalid = dict(FIXTURE, schema_version=2)
    with pytest.raises(IpcProtocolError):
        validate_envelope(invalid)

    invalid = dict(FIXTURE, message_id="not-a-uuid")
    with pytest.raises(IpcProtocolError):
        validate_envelope(invalid)

    invalid = dict(FIXTURE, correlation_id="not-a-uuid")
    with pytest.raises(IpcProtocolError):
        validate_envelope(invalid)


def test_python_ipc_rejects_unknown_fields_types_and_payloads():
    invalid = dict(FIXTURE, unexpected=True)
    with pytest.raises(IpcProtocolError):
        validate_envelope(invalid)

    invalid = dict(FIXTURE, message_type="shell_command")
    with pytest.raises(IpcProtocolError):
        validate_envelope(invalid)

    invalid = dict(FIXTURE, payload=[])
    with pytest.raises(IpcProtocolError):
        validate_envelope(invalid)


def test_python_ipc_rejects_invalid_frame_lengths_and_truncation():
    with pytest.raises(IpcProtocolError):
        read_frame(MemoryConnection(struct.pack(">I", 0)))

    with pytest.raises(IpcProtocolError):
        read_frame(MemoryConnection(struct.pack(">I", 1024 * 1024 + 1)))

    with pytest.raises(ConnectionError):
        read_frame(MemoryConnection(struct.pack(">I", 4) + b"{}"))


def test_python_ipc_rejects_malformed_json():
    connection = MemoryConnection(struct.pack(">I", 1) + b"{")
    with pytest.raises(IpcProtocolError):
        read_frame(connection)

@pytest.mark.skipif(__import__("os").name == "nt", reason="Unix-domain-socket integration test")
def test_local_ipc_client_authenticates_same_user_server(tmp_path):
    import os
    import socket
    import threading

    from dbsare.ipc import LocalIpcClient, encode_frame, read_frame

    socket_path = tmp_path / "dbsare-test.sock"
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(str(socket_path))
    os.chmod(socket_path, 0o600)
    listener.listen(1)

    def serve_once():
        connection, _ = listener.accept()
        with connection:
            request = read_frame(connection)
            response = dict(
                request,
                message_type="health_response",
                payload={"status": "ok"},
            )
            connection.sendall(encode_frame(response))
        listener.close()

    worker = threading.Thread(target=serve_once, daemon=True)
    worker.start()
    with LocalIpcClient(str(socket_path), expected_peer_pid=os.getpid()) as client:
        response = client.request(FIXTURE)
        assert client.peer_pid == os.getpid()
        assert response["message_type"] == "health_response"
        assert response["payload"] == {"status": "ok"}
    worker.join(timeout=2)
    assert not worker.is_alive()

def test_python_ipc_response_must_match_request_identifiers():
    from dbsare.ipc import LocalIpcClient

    mismatched = dict(FIXTURE, message_id="123e4567-e89b-42d3-a456-426614174099")
    client = LocalIpcClient("unused")
    client._connection = MemoryConnection(encode_frame(mismatched))
    with pytest.raises(IpcProtocolError):
        client.request(FIXTURE)

def test_python_ipc_envelope_factory_creates_supported_shutdown_request():
    envelope = create_envelope("shutdown_request", {})
    validate_envelope(envelope)
    assert envelope["schema_version"] == 1
    assert envelope["message_type"] == "shutdown_request"
    assert envelope["correlation_id"] is None


def test_python_ipc_envelope_factory_supports_telemetry_snapshot():
    envelope = create_envelope("telemetry_snapshot_request", {})
    validate_envelope(envelope)
    assert envelope["message_type"] == "telemetry_snapshot_request"


def test_python_ipc_envelope_factory_supports_response_ack():
    envelope = create_envelope("response_ack", {})
    validate_envelope(envelope)
    assert envelope["message_type"] == "response_ack"
