"""Explicit service lifecycle with rollback of only successfully started hooks."""
from dataclasses import dataclass
from enum import Enum
from typing import Callable


class Lifecycle(str, Enum):
    STOPPED = "stopped"
    STARTING = "starting"
    RUNNING = "running"
    STOPPING = "stopping"
    FAILED = "failed"


@dataclass
class ServiceState:
    lifecycle: Lifecycle = Lifecycle.STOPPED
    failure: str | None = None

    @property
    def running(self) -> bool:
        return self.lifecycle is Lifecycle.RUNNING


class DBSAREService:
    def __init__(self) -> None:
        self.state = ServiceState()
        self._hooks: list[tuple[Callable[[], None], Callable[[], None]]] = []
        self._active_stops: list[Callable[[], None]] = []

    def add_hook(self, start: Callable[[], None], stop: Callable[[], None]) -> None:
        if self.state.lifecycle is not Lifecycle.STOPPED:
            raise RuntimeError("hooks can only be registered while stopped")
        self._hooks.append((start, stop))

    def start(self) -> None:
        if self.state.lifecycle is Lifecycle.RUNNING:
            return
        if self.state.lifecycle is not Lifecycle.STOPPED:
            raise RuntimeError(f"cannot start from {self.state.lifecycle.value}")

        self.state.lifecycle = Lifecycle.STARTING
        try:
            for start, stop in self._hooks:
                start()
                self._active_stops.append(stop)
        except Exception as exc:
            rollback_errors = self._run_stops()
            self.state.lifecycle = Lifecycle.FAILED
            details = [type(exc).__name__, *rollback_errors]
            self.state.failure = ", ".join(details)
            raise

        self.state.lifecycle = Lifecycle.RUNNING
        self.state.failure = None

    def _run_stops(self) -> list[str]:
        errors: list[str] = []
        remaining: list[Callable[[], None]] = []
        for stop in reversed(self._active_stops):
            try:
                stop()
            except Exception as exc:
                errors.append(type(exc).__name__)
                remaining.append(stop)
        self._active_stops = list(reversed(remaining))
        return errors

    def stop(self) -> None:
        if self.state.lifecycle is Lifecycle.STOPPED:
            return
        if self.state.lifecycle not in (Lifecycle.RUNNING, Lifecycle.FAILED):
            raise RuntimeError(f"cannot stop from {self.state.lifecycle.value}")

        self.state.lifecycle = Lifecycle.STOPPING
        errors = self._run_stops()
        self.state.lifecycle = Lifecycle.FAILED if errors else Lifecycle.STOPPED
        self.state.failure = ", ".join(errors) if errors else None
        if errors:
            raise RuntimeError("one or more shutdown hooks failed")
