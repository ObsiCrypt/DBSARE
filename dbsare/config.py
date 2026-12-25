"""Validated portable configuration; defaults < environment < explicit overrides."""
from dataclasses import dataclass
import os
from pathlib import Path
import platform

from .errors import DBSAREError, ErrorCode


def default_data_dir(environ=None) -> Path:
    env = os.environ if environ is None else environ
    if platform.system() == "Windows":
        root = env.get("LOCALAPPDATA") or str(Path.home() / "AppData" / "Local")
        return Path(root) / "DBSARE"
    root = env.get("XDG_DATA_HOME") or str(Path.home() / ".local" / "share")
    return Path(root) / "dbsare"


@dataclass(frozen=True)
class Config:
    data_dir: str = str(default_data_dir())
    mode: str = "observe"
    rust_runtime_executable: str | None = None

    def __post_init__(self) -> None:
        if not isinstance(self.data_dir, str) or not self.data_dir.strip():
            raise DBSAREError(
                ErrorCode.CONFIGURATION,
                "DBSARE_DATA_DIR must be a non-empty path",
            )
        normalized_data_dir = Path(self.data_dir).expanduser()
        object.__setattr__(self, "data_dir", str(normalized_data_dir))
        if not normalized_data_dir.is_absolute():
            raise DBSAREError(
                ErrorCode.CONFIGURATION,
                "DBSARE_DATA_DIR must be an absolute path",
            )
        if self.mode != "observe":
            raise DBSAREError(
                ErrorCode.CONFIGURATION,
                "only observe mode is enabled",
            )
        if self.rust_runtime_executable is not None:
            if not isinstance(self.rust_runtime_executable, str) or not self.rust_runtime_executable.strip():
                raise DBSAREError(
                    ErrorCode.CONFIGURATION,
                    "DBSARE_RUST_RUNTIME must be an absolute executable path",
                )
            normalized_runtime = Path(self.rust_runtime_executable).expanduser()
            if not normalized_runtime.is_absolute():
                raise DBSAREError(
                    ErrorCode.CONFIGURATION,
                    "DBSARE_RUST_RUNTIME must be an absolute executable path",
                )
            object.__setattr__(self, "rust_runtime_executable", str(normalized_runtime))

    @classmethod
    def from_env(cls, **overrides: str) -> "Config":
        data_dir = os.getenv("DBSARE_DATA_DIR", str(default_data_dir()))
        mode = os.getenv("DBSARE_MODE", "observe")
        runtime = os.getenv("DBSARE_RUST_RUNTIME") or None
        data_dir = overrides.pop("data_dir", data_dir)
        mode = overrides.pop("mode", mode)
        runtime = overrides.pop("rust_runtime_executable", runtime)
        if overrides:
            raise DBSAREError(
                ErrorCode.CONFIGURATION,
                "unknown configuration override",
            )
        return cls(
            data_dir=data_dir,
            mode=mode,
            rust_runtime_executable=runtime,
        )
