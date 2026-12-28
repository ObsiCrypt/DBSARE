"""Lifecycle supervisor for the unprivileged Rust infrastructure runtime."""
from __future__ import annotations

import os
import queue
import stat
import subprocess
import threading
from pathlib import Path

from .client import IpcProtocolError, LocalIpcClient, create_envelope


class RustRuntimeSupervisor:
    """Start, health-check, and gracefully stop one Rust runtime process.

    The child is launched directly (never through a shell). On Linux, its UDS
    must live in a dedicated current-user-owned runtime directory with mode 0700.
    """

    def __init__(
        self,
        startup_timeout: float = 10.0,
        request_timeout: float = 5.0,
        shutdown_timeout: float = 5.0,
    ) -> None:
        self.startup_timeout = startup_timeout
        self.request_timeout = request_timeout
        self.shutdown_timeout = shutdown_timeout
        self.process: subprocess.Popen[str] | None = None
        self.address: str | None = None
        self._request_gate = threading.Lock()

    @property
    def is_running(self) -> bool:
        return self.process is not None and self.process.poll() is None

    def start(
        self,
        executable: str | Path,
        address: str,
        runtime_dir: str | Path | None = None,
        log_path: str | Path | None = None,
    ) -> int:
        if self.is_running:
            raise RuntimeError("Rust runtime is already running")

        binary = Path(executable).expanduser().resolve()
        if not binary.is_file():
            raise FileNotFoundError(binary)

        if os.name != "nt":
            socket_path = Path(address)
            if not socket_path.is_absolute():
                raise ValueError("Linux IPC socket path must be absolute")
            private_dir = Path(runtime_dir) if runtime_dir is not None else socket_path.parent
            if private_dir != socket_path.parent:
                raise ValueError("runtime_dir must be the socket's parent directory")
            private_dir.mkdir(parents=True, mode=0o700, exist_ok=True)
            metadata = private_dir.stat()
            if (
                metadata.st_uid != os.geteuid()
                or stat.S_IMODE(metadata.st_mode) & 0o077
            ):
                raise PermissionError(
                    "runtime directory must be owned by the current user and have mode 0700"
                )

        stderr_target = subprocess.DEVNULL
        log_handle = None
        if log_path is not None:
            log_file = Path(log_path)
            log_file.parent.mkdir(parents=True, exist_ok=True)
            descriptor = os.open(
                log_file,
                os.O_WRONLY | os.O_CREAT | os.O_APPEND,
                0o600,
            )
            log_handle = os.fdopen(descriptor, "ab", buffering=0)
            stderr_target = log_handle

        creationflags = (
            getattr(subprocess, "CREATE_NO_WINDOW", 0) if os.name == "nt" else 0
        )
        try:
            process = subprocess.Popen(
                [str(binary), address],
                shell=False,
                stdin=subprocess.DEVNULL,
                stdout=subprocess.PIPE,
                stderr=stderr_target,
                text=True,
                bufsize=1,
                creationflags=creationflags,
            )
        finally:
            if log_handle is not None:
                log_handle.close()

        ready_queue: queue.Queue[str | BaseException] = queue.Queue(maxsize=1)

        def read_ready_line() -> None:
            try:
                ready_queue.put(process.stdout.readline() if process.stdout else "")
            except BaseException as error:  # propagate reader failure to the caller
                ready_queue.put(error)

        threading.Thread(target=read_ready_line, daemon=True).start()
        try:
            ready = ready_queue.get(timeout=self.startup_timeout)
        except queue.Empty as error:
            self._terminate(process)
            raise TimeoutError("Rust runtime did not become ready in time") from error

        if isinstance(ready, BaseException):
            self._terminate(process)
            raise RuntimeError("failed while reading Rust runtime readiness") from ready
        if ready.strip() != "READY":
            self._terminate(process)
            raise RuntimeError(f"Rust runtime failed to become ready: {ready.strip()!r}")
        if process.poll() is not None:
            raise RuntimeError("Rust runtime exited immediately after startup")

        self.process = process
        self.address = address
        return process.pid

    def request(
        self,
        message_type: str,
        payload: dict | None = None,
        timeout: float | None = None,
    ) -> dict:
        process = self.process
        if process is None or process.poll() is not None or self.address is None:
            raise RuntimeError("Rust runtime is not running")
        if not self._request_gate.acquire(blocking=False):
            raise TimeoutError("Rust runtime request capacity is full")
        try:
            envelope = create_envelope(message_type, payload or {})
            with LocalIpcClient(
                self.address,
                timeout=self.request_timeout if timeout is None else timeout,
                expected_peer_pid=process.pid,
            ) as client:
                return client.request(envelope)
        finally:
            self._request_gate.release()

    def health(self) -> dict:
        return self.request("health_request", {"request": "status"})

    def telemetry_snapshot(self) -> dict:
        return self.request("telemetry_snapshot_request", {}, timeout=max(self.request_timeout, 15.0))

    def stop(self) -> int | None:
        process = self.process
        if process is None:
            return None

        if process.poll() is None:
            try:
                response = self.request("shutdown_request", {})
                if response["message_type"] != "shutdown_response":
                    raise RuntimeError("Rust runtime returned an invalid shutdown response")
            except (OSError, TimeoutError, ConnectionError, RuntimeError, IpcProtocolError):
                # A failed graceful shutdown falls back to bounded process termination.
                pass

            try:
                process.wait(timeout=self.shutdown_timeout)
            except subprocess.TimeoutExpired:
                process.terminate()
                try:
                    process.wait(timeout=2.0)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait(timeout=2.0)

        if process.stdout is not None:
            process.stdout.close()
        self.process = None
        self.address = None
        return process.returncode

    @staticmethod
    def _terminate(process: subprocess.Popen[str]) -> None:
        if process.poll() is None:
            process.terminate()
            try:
                process.wait(timeout=2.0)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(timeout=2.0)
        if process.stdout is not None:
            process.stdout.close()
