"""Stable application error categories."""
from dataclasses import dataclass
from enum import Enum

class ErrorCode(str, Enum):
    CONFIGURATION = "configuration_error"
    VALIDATION = "validation_error"
    NOT_FOUND = "not_found"
    CONFLICT = "conflict"
    UNAVAILABLE = "unavailable"
    INTERNAL = "internal_error"
    POLICY_DENIED = "policy_denied"

@dataclass(frozen=True)
class DBSAREError(Exception):
    code: ErrorCode
    message: str
    retryable: bool = False
    def __str__(self) -> str:
        return self.message
    def as_dict(self) -> dict:
        return {"schema":"dbsare.error","schema_version":1,"code":self.code.value,"message":self.message,"retryable":self.retryable}
