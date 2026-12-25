"""DBSARE local IPC client and protocol."""
from .client import (
    ENVELOPE_SCHEMA,
    MAX_FRAME_BYTES,
    SCHEMA_VERSION,
    IpcProtocolError,
    LocalIpcClient,
    create_envelope,
    encode_frame,
    read_frame,
    validate_envelope,
)

__all__ = [
    "ENVELOPE_SCHEMA",
    "MAX_FRAME_BYTES",
    "SCHEMA_VERSION",
    "IpcProtocolError",
    "LocalIpcClient",
    "create_envelope",
    "encode_frame",
    "read_frame",
    "validate_envelope",
]
