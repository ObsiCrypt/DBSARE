"""Strict standard-library validation for untrusted Rust telemetry envelopes."""
from __future__ import annotations

import json
import math
import uuid
from typing import Any

MAX_PROCESS_EVENTS = 128
MAX_NETWORK_INTERFACES = 32
MAX_SERVICE_EVENTS = 256
MAX_BATCH_EVENTS = 1 + MAX_PROCESS_EVENTS + MAX_NETWORK_INTERFACES + MAX_SERVICE_EVENTS
MAX_BATCH_BYTES = 48 * 1024

_EVENT_FIELDS = {
    "schema",
    "schema_version",
    "event_id",
    "correlation_id",
    "observed_at_unix_ms",
    "platform",
    "event_type",
    "collector",
    "sensitivity",
    "payload",
}
_COLLECTOR_FIELDS = {"name", "version", "method"}


class TelemetryValidationError(ValueError):
    """Raised when a telemetry event or batch violates its contract."""


def _is_uuid4(value: Any) -> bool:
    if not isinstance(value, str):
        return False
    try:
        parsed = uuid.UUID(value)
    except (ValueError, AttributeError):
        return False
    return parsed.version == 4 and str(parsed) == value


def _bounded_text(value: Any, field: str, maximum: int, *, allow_empty: bool = False) -> None:
    if not isinstance(value, str) or len(value) > maximum or (not allow_empty and not value):
        raise TelemetryValidationError(f"{field} is outside its allowed text bounds")


def _integer(value: Any, field: str, *, nullable: bool = False) -> None:
    if nullable and value is None:
        return
    if type(value) is not int or value < 0:
        raise TelemetryValidationError(f"{field} must be a non-negative integer")


def _number(value: Any, field: str, *, nullable: bool = False) -> None:
    if nullable and value is None:
        return
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        raise TelemetryValidationError(f"{field} must be a finite non-negative number")
    try:
        finite = math.isfinite(value)
    except (OverflowError, TypeError):
        finite = False
    if not finite or value < 0 or value > 100000:
        raise TelemetryValidationError(f"{field} must be a finite non-negative number within bounds")


def validate_telemetry_event(
    event: dict[str, Any],
    *,
    expected_correlation_id: str | None = None,
) -> None:
    if not isinstance(event, dict) or set(event) != _EVENT_FIELDS:
        raise TelemetryValidationError("telemetry event fields do not match schema v1")
    if event["schema"] != "dbsare.telemetry-event" or type(event["schema_version"]) is not int or event["schema_version"] != 1:
        raise TelemetryValidationError("unsupported telemetry event schema/version")
    if not _is_uuid4(event["event_id"]):
        raise TelemetryValidationError("event_id must be canonical UUIDv4")
    correlation_id = event["correlation_id"]
    if correlation_id is not None and not _is_uuid4(correlation_id):
        raise TelemetryValidationError("correlation_id must be canonical UUIDv4 or null")
    if expected_correlation_id is not None and correlation_id != expected_correlation_id:
        raise TelemetryValidationError("telemetry correlation_id does not match the IPC request")
    _integer(event["observed_at_unix_ms"], "observed_at_unix_ms")
    if not isinstance(event["platform"], str) or event["platform"] not in {"windows", "linux"}:
        raise TelemetryValidationError("unsupported telemetry platform")
    if not isinstance(event["event_type"], str) or event["event_type"] not in {
        "host.snapshot",
        "process.snapshot",
        "network_interface.snapshot",
        "service.snapshot",
    }:
        raise TelemetryValidationError("unknown telemetry event type")
    if not isinstance(event["sensitivity"], str) or event["sensitivity"] not in {"internal", "restricted"}:
        raise TelemetryValidationError("invalid telemetry sensitivity")
    collector = event["collector"]
    if not isinstance(collector, dict) or set(collector) != _COLLECTOR_FIELDS:
        raise TelemetryValidationError("collector metadata fields do not match schema")
    _bounded_text(collector["name"], "collector.name", 128)
    _bounded_text(collector["version"], "collector.version", 32)
    _bounded_text(collector["method"], "collector.method", 128)

    payload = event["payload"]
    if not isinstance(payload, dict):
        raise TelemetryValidationError("telemetry payload must be an object")

    if event["event_type"] == "host.snapshot":
        required = {
            "os_name", "os_version", "kernel_version", "architecture",
            "cpu_count", "memory_total_bytes", "memory_used_bytes", "uptime_seconds",
        }
        if set(payload) != required:
            raise TelemetryValidationError("host snapshot payload fields do not match schema")
        for key in ("os_name", "os_version", "kernel_version"):
            if payload[key] is not None:
                _bounded_text(payload[key], f"payload.{key}", 128, allow_empty=True)
        _bounded_text(payload["architecture"], "payload.architecture", 32)
        for key in ("cpu_count", "memory_total_bytes", "memory_used_bytes", "uptime_seconds"):
            _integer(payload[key], f"payload.{key}")

    elif event["event_type"] == "process.snapshot":
        required = {
            "pid", "parent_pid", "name", "status", "cpu_usage_percent",
            "memory_bytes", "start_time_unix_seconds",
        }
        if set(payload) != required:
            raise TelemetryValidationError("process snapshot payload fields do not match schema")
        _integer(payload["pid"], "payload.pid")
        _integer(payload["parent_pid"], "payload.parent_pid", nullable=True)
        _bounded_text(payload["name"], "payload.name", 128, allow_empty=True)
        _bounded_text(payload["status"], "payload.status", 64)
        _number(payload["cpu_usage_percent"], "payload.cpu_usage_percent", nullable=True)
        _integer(payload["memory_bytes"], "payload.memory_bytes", nullable=True)
        _integer(payload["start_time_unix_seconds"], "payload.start_time_unix_seconds", nullable=True)

    elif event["event_type"] == "network_interface.snapshot":
        required = {
            "interface_name", "bytes_received_total", "bytes_transmitted_total",
            "bytes_received_delta", "bytes_transmitted_delta",
        }
        if set(payload) != required:
            raise TelemetryValidationError("network snapshot payload fields do not match schema")
        _bounded_text(payload["interface_name"], "payload.interface_name", 64)
        for key in (
            "bytes_received_total", "bytes_transmitted_total",
            "bytes_received_delta", "bytes_transmitted_delta",
        ):
            _integer(payload[key], f"payload.{key}")

    else:
        required = {"manager", "name", "state"}
        if set(payload) != required:
            raise TelemetryValidationError("service snapshot payload fields do not match schema")
        _bounded_text(payload["manager"], "payload.manager", 64)
        _bounded_text(payload["name"], "payload.name", 256)
        _bounded_text(payload["state"], "payload.state", 64)


def validate_telemetry_batch(
    payload: dict[str, Any],
    *,
    expected_correlation_id: str | None = None,
) -> list[dict[str, Any]]:
    if not isinstance(payload, dict) or set(payload) != {
        "observed_at_unix_ms", "events", "truncated"
    }:
        raise TelemetryValidationError("telemetry batch fields do not match schema v1")
    import json

    if len(json.dumps(payload, ensure_ascii=False, separators=(",", ":")).encode("utf-8")) > MAX_BATCH_BYTES:
        raise TelemetryValidationError("telemetry batch exceeds the bounded response byte budget")
    _integer(payload["observed_at_unix_ms"], "batch.observed_at_unix_ms")
    if type(payload["truncated"]) is not bool:
        raise TelemetryValidationError("batch.truncated must be a boolean")
    events = payload["events"]
    if not isinstance(events, list) or not 1 <= len(events) <= MAX_BATCH_EVENTS:
        raise TelemetryValidationError("telemetry batch event count is outside its bounds")

    ids: set[str] = set()
    host_count = process_count = network_count = service_count = 0
    for event in events:
        validate_telemetry_event(
            event,
            expected_correlation_id=expected_correlation_id,
        )
        if event["observed_at_unix_ms"] != payload["observed_at_unix_ms"]:
            raise TelemetryValidationError("event timestamps do not match batch timestamp")
        if event["event_id"] in ids:
            raise TelemetryValidationError("duplicate telemetry event_id in batch")
        ids.add(event["event_id"])
        host_count += event["event_type"] == "host.snapshot"
        process_count += event["event_type"] == "process.snapshot"
        network_count += event["event_type"] == "network_interface.snapshot"
        service_count += event["event_type"] == "service.snapshot"

    if (
        host_count != 1
        or process_count > MAX_PROCESS_EVENTS
        or network_count > MAX_NETWORK_INTERFACES
        or service_count > MAX_SERVICE_EVENTS
    ):
        raise TelemetryValidationError("telemetry batch violates per-type event limits")
    return events
