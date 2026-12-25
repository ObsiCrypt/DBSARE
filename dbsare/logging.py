"""Standard-library JSON diagnostics with defensive key and message redaction."""
import json
import logging
import re
from datetime import datetime, timezone

from .identifiers import current_correlation_id

_SENSITIVE = re.compile(
    r"(password|passwd|secret|token|api[_-]?key|authorization|cookie|credential)",
    re.I,
)
_SECRET_ASSIGNMENT = re.compile(
    r"(?i)\\b(password|passwd|secret|token|api[_-]?key|authorization|cookie|credential)"
    r"(\\s*[:=]\\s*)(?:Bearer\\s+[A-Za-z0-9._~+/-]+=*|\\"[^\\"]*\\"|'[^']*'|[^\\s,;]+)"
)
_BEARER = re.compile(r"(?i)\\bBearer\\s+[A-Za-z0-9._~+/-]+=*")


def _safe(value, key=""):
    if _SENSITIVE.search(key):
        return "[REDACTED]"
    if isinstance(value, dict):
        return {str(k): _safe(v, str(k)) for k, v in list(value.items())[:64]}
    if isinstance(value, (list, tuple)):
        return [_safe(v) for v in value[:64]]
    if isinstance(value, str):
        return value[:2048]
    if value is None or isinstance(value, (bool, int, float)):
        return value
    return str(value)[:2048]


def _safe_message(value: str) -> str:
    message = _SECRET_ASSIGNMENT.sub(r"\\1\\2[REDACTED]", value)
    message = _BEARER.sub("Bearer [REDACTED]", message)
    return message[:2048]


class JSONFormatter(logging.Formatter):
    def format(self, record):
        event = {
            "timestamp": datetime.now(timezone.utc).isoformat(),
            "severity": record.levelname.lower(),
            "component": record.name,
            "event": _safe_message(record.getMessage()),
            "correlation_id": current_correlation_id(),
        }
        fields = getattr(record, "fields", None)
        if isinstance(fields, dict):
            event["fields"] = _safe(fields)
        if record.exc_info:
            event["exception_type"] = (
                record.exc_info[0].__name__ if record.exc_info[0] else "Exception"
            )
        return json.dumps(event, separators=(",", ":"), ensure_ascii=False, allow_nan=False)


def get_logger(name: str) -> logging.Logger:
    return logging.getLogger(name)
