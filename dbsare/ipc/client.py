"""Cross-platform Python client for the DBSARE local IPC protocol."""
from __future__ import annotations

import json
import os
import socket
import stat
import struct
from typing import Any

from dbsare.identifiers import current_correlation_id, is_valid_id, new_id

ENVELOPE_SCHEMA = "dbsare.ipc-envelope"
SCHEMA_VERSION = 1
MAX_FRAME_BYTES = 1024 * 1024
MESSAGE_TYPES = {"health_request", "health_response", "shutdown_request", "shutdown_response", "telemetry_snapshot_request", "telemetry_snapshot_response", "response_ack", "error"}


class IpcProtocolError(ValueError):
    """Raised when an IPC frame or envelope violates the protocol."""


def create_envelope(
    message_type: str,
    payload: dict[str, Any],
    correlation_id: str | None = None,
) -> dict[str, Any]:
    if correlation_id is None:
        correlation_id = current_correlation_id()
    envelope = {
        "schema": ENVELOPE_SCHEMA,
        "schema_version": SCHEMA_VERSION,
        "message_id": new_id(),
        "correlation_id": correlation_id,
        "message_type": message_type,
        "payload": payload,
    }
    validate_envelope(envelope)
    return envelope

def validate_envelope(envelope: dict[str, Any]) -> None:
    if not isinstance(envelope, dict):
        raise IpcProtocolError("IPC envelope must be an object")
    expected = {
        "schema",
        "schema_version",
        "message_id",
        "correlation_id",
        "message_type",
        "payload",
    }
    if set(envelope) != expected:
        raise IpcProtocolError("IPC envelope fields do not match schema v1")
    if envelope["schema"] != ENVELOPE_SCHEMA:
        raise IpcProtocolError("unsupported IPC envelope schema")
    if type(envelope["schema_version"]) is not int or envelope["schema_version"] != SCHEMA_VERSION:
        raise IpcProtocolError("unsupported IPC schema version")
    if not isinstance(envelope["message_id"], str) or not is_valid_id(
        envelope["message_id"]
    ):
        raise IpcProtocolError("message_id must be a canonical UUIDv4")
    correlation_id = envelope["correlation_id"]
    if correlation_id is not None and (
        not isinstance(correlation_id, str) or not is_valid_id(correlation_id)
    ):
        raise IpcProtocolError("correlation_id must be a canonical UUIDv4 or null")
    if not isinstance(envelope["message_type"], str) or envelope["message_type"] not in MESSAGE_TYPES:
        raise IpcProtocolError("unknown IPC message type")
    if not isinstance(envelope["payload"], dict):
        raise IpcProtocolError("IPC payload must be an object")


def encode_frame(envelope: dict[str, Any]) -> bytes:
    validate_envelope(envelope)
    try:
        payload = json.dumps(
            envelope,
            separators=(",", ":"),
            ensure_ascii=False,
            allow_nan=False,
        ).encode("utf-8")
    except (TypeError, ValueError, UnicodeEncodeError) as exc:
        raise IpcProtocolError("IPC envelope is not JSON serializable") from exc
    if not payload or len(payload) > MAX_FRAME_BYTES:
        raise IpcProtocolError("IPC frame length is outside the allowed range")
    return struct.pack(">I", len(payload)) + payload


def _recv_exact(connection, length: int) -> bytes:
    chunks = bytearray()
    while len(chunks) < length:
        chunk = connection.recv(length - len(chunks))
        if not chunk:
            raise ConnectionError("IPC peer disconnected during a frame")
        chunks.extend(chunk)
    return bytes(chunks)


def read_frame(connection) -> dict[str, Any]:
    header = _recv_exact(connection, 4)
    length = struct.unpack(">I", header)[0]
    if length == 0 or length > MAX_FRAME_BYTES:
        raise IpcProtocolError("IPC frame length is outside the allowed range")
    payload = _recv_exact(connection, length)
    try:
        envelope = json.loads(
            payload.decode("utf-8"),
            parse_constant=lambda value: (_ for _ in ()).throw(ValueError(value)),
        )
    except (UnicodeDecodeError, json.JSONDecodeError, ValueError) as exc:
        raise IpcProtocolError("IPC frame is not valid UTF-8 JSON") from exc
    validate_envelope(envelope)
    return envelope


class _WindowsNamedPipe:
    """Overlapped byte-mode named-pipe client with bounded I/O waits."""

    def __init__(self, pipe_name: str, timeout: float) -> None:
        import ctypes
        from ctypes import wintypes

        class OVERLAPPED(ctypes.Structure):
            _fields_ = [
                ("Internal", ctypes.c_size_t),
                ("InternalHigh", ctypes.c_size_t),
                ("Offset", wintypes.DWORD),
                ("OffsetHigh", wintypes.DWORD),
                ("hEvent", wintypes.HANDLE),
            ]

        self._ctypes = ctypes
        self._wintypes = wintypes
        self._overlapped_type = OVERLAPPED
        self._kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
        self._handle = None
        self.timeout = timeout

        kernel32 = self._kernel32
        kernel32.WaitNamedPipeW.argtypes = [wintypes.LPCWSTR, wintypes.DWORD]
        kernel32.WaitNamedPipeW.restype = wintypes.BOOL
        kernel32.CreateFileW.argtypes = [
            wintypes.LPCWSTR,
            wintypes.DWORD,
            wintypes.DWORD,
            wintypes.LPVOID,
            wintypes.DWORD,
            wintypes.DWORD,
            wintypes.HANDLE,
        ]
        kernel32.CreateFileW.restype = wintypes.HANDLE
        kernel32.SetNamedPipeHandleState.argtypes = [
            wintypes.HANDLE,
            ctypes.POINTER(wintypes.DWORD),
            wintypes.LPVOID,
            wintypes.LPVOID,
        ]
        kernel32.SetNamedPipeHandleState.restype = wintypes.BOOL
        kernel32.ReadFile.argtypes = [
            wintypes.HANDLE,
            wintypes.LPVOID,
            wintypes.DWORD,
            ctypes.POINTER(wintypes.DWORD),
            ctypes.POINTER(OVERLAPPED),
        ]
        kernel32.ReadFile.restype = wintypes.BOOL
        kernel32.WriteFile.argtypes = [
            wintypes.HANDLE,
            wintypes.LPCVOID,
            wintypes.DWORD,
            ctypes.POINTER(wintypes.DWORD),
            ctypes.POINTER(OVERLAPPED),
        ]
        kernel32.WriteFile.restype = wintypes.BOOL
        kernel32.CreateEventW.argtypes = [
            wintypes.LPVOID,
            wintypes.BOOL,
            wintypes.BOOL,
            wintypes.LPCWSTR,
        ]
        kernel32.CreateEventW.restype = wintypes.HANDLE
        kernel32.WaitForSingleObject.argtypes = [wintypes.HANDLE, wintypes.DWORD]
        kernel32.WaitForSingleObject.restype = wintypes.DWORD
        kernel32.GetOverlappedResult.argtypes = [
            wintypes.HANDLE,
            ctypes.POINTER(OVERLAPPED),
            ctypes.POINTER(wintypes.DWORD),
            wintypes.BOOL,
        ]
        kernel32.GetOverlappedResult.restype = wintypes.BOOL
        kernel32.CancelIoEx.argtypes = [
            wintypes.HANDLE,
            ctypes.POINTER(OVERLAPPED),
        ]
        kernel32.CancelIoEx.restype = wintypes.BOOL
        kernel32.GetNamedPipeServerProcessId.argtypes = [
            wintypes.HANDLE,
            ctypes.POINTER(wintypes.DWORD),
        ]
        kernel32.GetNamedPipeServerProcessId.restype = wintypes.BOOL
        kernel32.CloseHandle.argtypes = [wintypes.HANDLE]
        kernel32.CloseHandle.restype = wintypes.BOOL

        if not kernel32.WaitNamedPipeW(pipe_name, max(1, int(timeout * 1000))):
            raise ctypes.WinError(ctypes.get_last_error())

        handle = kernel32.CreateFileW(
            pipe_name,
            0x80000000 | 0x40000000,  # GENERIC_READ | GENERIC_WRITE
            0,
            None,
            3,  # OPEN_EXISTING
            0x80 | 0x40000000,  # FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OVERLAPPED
            None,
        )
        if handle == ctypes.c_void_p(-1).value:
            raise ctypes.WinError(ctypes.get_last_error())
        self._handle = handle

        mode = wintypes.DWORD(0x00000000)  # PIPE_READMODE_BYTE
        if not kernel32.SetNamedPipeHandleState(handle, ctypes.byref(mode), None, None):
            error = ctypes.WinError(ctypes.get_last_error())
            self.close()
            raise error

        server_pid = wintypes.DWORD()
        if not kernel32.GetNamedPipeServerProcessId(handle, ctypes.byref(server_pid)):
            error = ctypes.WinError(ctypes.get_last_error())
            self.close()
            raise error
        self.server_pid = server_pid.value

    def _overlapped_io(self, operation, buffer, length: int) -> int:
        ctypes = self._ctypes
        wintypes = self._wintypes
        kernel32 = self._kernel32
        overlapped = self._overlapped_type()
        event = kernel32.CreateEventW(None, True, False, None)
        if not event:
            raise ctypes.WinError(ctypes.get_last_error())
        overlapped.hEvent = event
        try:
            completed = operation(
                self._handle,
                buffer,
                length,
                None,
                ctypes.byref(overlapped),
            )
            if not completed:
                error = ctypes.get_last_error()
                if error != 997:  # ERROR_IO_PENDING
                    raise ctypes.WinError(error)

            wait_result = kernel32.WaitForSingleObject(
                event, max(1, int(self.timeout * 1000))
            )
            if wait_result == 258:  # WAIT_TIMEOUT
                kernel32.CancelIoEx(self._handle, ctypes.byref(overlapped))
                kernel32.WaitForSingleObject(event, 0xFFFFFFFF)  # INFINITE
                raise TimeoutError("Windows named-pipe I/O timed out")
            if wait_result != 0:  # WAIT_OBJECT_0
                raise ctypes.WinError(ctypes.get_last_error())

            transferred = wintypes.DWORD()
            if not kernel32.GetOverlappedResult(
                self._handle,
                ctypes.byref(overlapped),
                ctypes.byref(transferred),
                False,
            ):
                raise ctypes.WinError(ctypes.get_last_error())
            return transferred.value
        finally:
            kernel32.CloseHandle(event)

    def sendall(self, payload: bytes) -> None:
        offset = 0
        while offset < len(payload):
            remaining = payload[offset:]
            buffer = self._ctypes.create_string_buffer(remaining)
            written = self._overlapped_io(
                self._kernel32.WriteFile, buffer, len(remaining)
            )
            if written == 0:
                raise ConnectionError("Windows named pipe closed during write")
            offset += written

    def recv(self, length: int) -> bytes:
        buffer = self._ctypes.create_string_buffer(length)
        received = self._overlapped_io(self._kernel32.ReadFile, buffer, length)
        if received == 0:
            return b""
        return buffer.raw[:received]

    def close(self) -> None:
        if self._handle is not None:
            self._kernel32.CloseHandle(self._handle)
            self._handle = None


class LocalIpcClient:
    """Request/response client; OS-level socket/pipe ACLs authenticate the peer."""

    def __init__(
        self,
        address: str,
        timeout: float = 5.0,
        expected_peer_pid: int | None = None,
    ) -> None:
        self.address = address
        self.timeout = timeout
        self.expected_peer_pid = expected_peer_pid
        self.peer_pid: int | None = None
        self._connection = None

    def connect(self) -> None:
        if self._connection is not None:
            return
        if os.name == "nt":
            pipe = self.address
            prefix = "\\\\.\\pipe\\"
            if not pipe.startswith(prefix):
                pipe = prefix + pipe
            connection = _WindowsNamedPipe(pipe, self.timeout)
            if (
                self.expected_peer_pid is not None
                and connection.server_pid != self.expected_peer_pid
            ):
                connection.close()
                raise PermissionError("named-pipe server PID does not match expected peer")
            self.peer_pid = connection.server_pid
            self._connection = connection
        else:
            socket_path = os.fspath(self.address)
            metadata = os.stat(socket_path, follow_symlinks=False)
            if (
                not stat.S_ISSOCK(metadata.st_mode)
                or metadata.st_uid != os.geteuid()
                or stat.S_IMODE(metadata.st_mode) & 0o077
            ):
                raise PermissionError("IPC socket must be a private socket owned by this user")
            connection = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            connection.settimeout(self.timeout)
            try:
                connection.connect(socket_path)
                peer_option = getattr(socket, "SO_PEERCRED", None)
                if peer_option is None:
                    raise PermissionError("SO_PEERCRED is required for Linux IPC authentication")
                credentials = connection.getsockopt(
                    socket.SOL_SOCKET, peer_option, struct.calcsize("3i")
                )
                peer_pid, peer_uid, _peer_gid = struct.unpack("3i", credentials)
                if peer_uid != os.geteuid():
                    raise PermissionError("IPC server UID does not match current user")
                if (
                    self.expected_peer_pid is not None
                    and peer_pid != self.expected_peer_pid
                ):
                    raise PermissionError("IPC server PID does not match expected peer")
                self.peer_pid = peer_pid
            except Exception:
                connection.close()
                raise
            self._connection = connection

    def request(self, envelope: dict[str, Any]) -> dict[str, Any]:
        if self._connection is None:
            self.connect()
        self._connection.sendall(encode_frame(envelope))
        response = read_frame(self._connection)
        if response["message_id"] != envelope["message_id"]:
            raise IpcProtocolError("IPC response message_id does not match request")
        if response["correlation_id"] != envelope["correlation_id"]:
            raise IpcProtocolError("IPC response correlation_id does not match request")
        if response["message_type"] == "telemetry_snapshot_response":
            acknowledgement = {
                "schema": ENVELOPE_SCHEMA,
                "schema_version": SCHEMA_VERSION,
                "message_id": response["message_id"],
                "correlation_id": response["correlation_id"],
                "message_type": "response_ack",
                "payload": {},
            }
            self._connection.sendall(encode_frame(acknowledgement))
        return response

    def close(self) -> None:
        if self._connection is not None:
            self._connection.close()
            self._connection = None

    def __enter__(self) -> "LocalIpcClient":
        self.connect()
        return self

    def __exit__(self, exc_type, exc, traceback) -> None:
        self.close()
