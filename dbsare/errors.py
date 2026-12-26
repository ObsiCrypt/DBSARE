"""Stable application error categories and the v1 shared envelope."""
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

    def __post_init__(self) -> None:
        if not isinstance(self.code, ErrorCode):
            raise TypeError("code must be an ErrorCode")
        if not isinstance(self.message, str) or not 1 <= len(self.message) <= 1024:
            raise ValueError("message must contain 1..=1024 characters")
        if not isinstance(self.retryable, bool):
            raise TypeError("retryable must be a bool")

    def __str__(self) -> str:
        return self.message

    def as_dict(self) -> dict:
        return {
            "schema": "dbsare.error",
            "schema_version": 1,
            "code": self.code.value,
            "message": self.message,
            "retryable": self.retryable,
        }
