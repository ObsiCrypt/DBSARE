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
    def __post_init__(self):
        if not isinstance(self.data_dir,str) or not self.data_dir.strip():
            raise DBSAREError(ErrorCode.CONFIGURATION,"DBSARE_DATA_DIR must be a non-empty path")
        if not Path(self.data_dir).expanduser().is_absolute():
            raise DBSAREError(ErrorCode.CONFIGURATION,"DBSARE_DATA_DIR must be an absolute path")
        if self.mode != "observe":
            raise DBSAREError(ErrorCode.CONFIGURATION,"only observe mode is enabled")
    @classmethod
    def from_env(cls, **overrides: str) -> "Config":
        data_dir=os.getenv("DBSARE_DATA_DIR",str(default_data_dir()))
        mode=os.getenv("DBSARE_MODE","observe")
        data_dir=overrides.pop("data_dir",data_dir)
        mode=overrides.pop("mode",mode)
        if overrides:
            raise DBSAREError(ErrorCode.CONFIGURATION,"unknown configuration override")
        return cls(data_dir=data_dir,mode=mode)
