"""UUIDv4 identifiers and request correlation context."""
from contextvars import ContextVar
import re
import uuid

_PATTERN = re.compile(r"^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$")
_context: ContextVar[str | None] = ContextVar("dbsare_correlation_id", default=None)

def new_id() -> str:
    """Generate an opaque UUIDv4; this value is never an authorization token."""
    return str(uuid.uuid4())

def is_valid_id(value: str) -> bool:
    return isinstance(value, str) and bool(_PATTERN.fullmatch(value))

def require_id(value: str) -> str:
    if not is_valid_id(value):
        raise ValueError("id must be a canonical UUIDv4 string")
    return value

def current_correlation_id() -> str | None:
    return _context.get()

class correlation_scope:
    def __init__(self, value: str | None = None):
        self.value = new_id() if value is None else require_id(value)
        self._token = None
    def __enter__(self) -> str:
        self._token = _context.set(self.value)
        return self.value
    def __exit__(self, exc_type, exc, tb) -> None:
        if self._token is not None:
            _context.reset(self._token)
            self._token = None
