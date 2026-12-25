"""Explicit service lifecycle with rollback after partial startup."""
from dataclasses import dataclass
from enum import Enum
from typing import Callable

class Lifecycle(str,Enum):
    STOPPED="stopped"
    STARTING="starting"
    RUNNING="running"
    STOPPING="stopping"
    FAILED="failed"

@dataclass
class ServiceState:
    lifecycle: Lifecycle = Lifecycle.STOPPED
    failure: str | None = None
    @property
    def running(self) -> bool:
        return self.lifecycle is Lifecycle.RUNNING

class DBSAREService:
    def __init__(self):
        self.state=ServiceState()
        self._hooks: list[tuple[Callable[[],None],Callable[[],None]]]=[]
    def add_hook(self,start: Callable[[],None],stop: Callable[[],None]):
        if self.state.lifecycle is not Lifecycle.STOPPED:
            raise RuntimeError("hooks can only be registered while stopped")
        self._hooks.append((start,stop))
    def start(self):
        if self.state.lifecycle is Lifecycle.RUNNING: return
        if self.state.lifecycle is not Lifecycle.STOPPED:
            raise RuntimeError(f"cannot start from {self.state.lifecycle.value}")
        self.state.lifecycle=Lifecycle.STARTING
        started=[]
        try:
            for start,stop in self._hooks:
                start()
                started.append(stop)
        except Exception as exc:
            for stop in reversed(started):
                try: stop()
                except Exception: pass
            self.state.lifecycle=Lifecycle.FAILED
            self.state.failure=type(exc).__name__
            raise
        self.state.lifecycle=Lifecycle.RUNNING
        self.state.failure=None
    def stop(self):
        if self.state.lifecycle is Lifecycle.STOPPED: return
        if self.state.lifecycle not in (Lifecycle.RUNNING,Lifecycle.FAILED):
            raise RuntimeError(f"cannot stop from {self.state.lifecycle.value}")
        self.state.lifecycle=Lifecycle.STOPPING
        errors=[]
        for _,stop in reversed(self._hooks):
            try: stop()
            except Exception as exc: errors.append(type(exc).__name__)
        self.state.lifecycle=Lifecycle.FAILED if errors else Lifecycle.STOPPED
        self.state.failure=", ".join(errors) if errors else None
        if errors: raise RuntimeError("one or more shutdown hooks failed")
