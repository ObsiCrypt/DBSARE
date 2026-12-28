"""DBSARE orchestration core."""
import os
from pathlib import Path

from .audit import AuditEvent
from .brain import Brain
from .config import Config
from .correlation import CorrelationEngine
from .environment import EnvironmentModel
from .evidence import Evidence, EvidencePipeline
from .identifiers import correlation_scope, current_correlation_id, new_id
from .investigation import InvestigationEngine
from .investigator import InvestigationPlanner
from .ipc import RustRuntimeSupervisor
from .memory import Memory
from .normalization import normalize
from .policy import PolicyEngine
from .reasoning import ReasoningEngine
from .service import DBSAREService
from .storage import SQLiteStore
from .telemetry import validate_telemetry_batch


class DBSARECore:
    def __init__(
        self,
        config: Config | None = None,
        store: SQLiteStore | None = None,
        *,
        owns_store: bool = False,
        runtime_supervisor: RustRuntimeSupervisor | None = None,
        runtime_executable: str | Path | None = None,
    ) -> None:
        if owns_store and store is None:
            raise ValueError("owns_store requires an injected store")
        self.config = config or Config.from_env()
        self.brain = Brain()
        self.environment = EnvironmentModel(self.brain)
        self.evidence = EvidencePipeline()
        self.store = store
        self.memory = Memory(store)
        self.reasoning = ReasoningEngine()
        self.correlation = CorrelationEngine()
        self.investigation = InvestigationEngine()
        self.planner = InvestigationPlanner()
        self.policy = PolicyEngine()
        self.audit: list[AuditEvent] = []
        self.service = DBSAREService()
        self._owns_store = owns_store
        self._closed = False

        self.runtime_supervisor = runtime_supervisor
        executable = runtime_executable or self.config.rust_runtime_executable
        self._runtime_executable = str(executable) if executable is not None else None
        self.runtime_address: str | None = None
        self.runtime_dir: Path | None = None

        if owns_store and store is not None:
            self.service.add_hook(lambda: None, store.close)

        if self._runtime_executable is not None:
            if self.runtime_supervisor is None:
                self.runtime_supervisor = RustRuntimeSupervisor()
            runtime_id = new_id().replace("-", "")[:12]
            if os.name == "nt":
                self.runtime_address = f"dbsare-{runtime_id}"
            else:
                self.runtime_dir = Path(self.config.data_dir).expanduser() / "runtime"
                self.runtime_address = str(self.runtime_dir / f"ipc-{runtime_id}.sock")
            self.service.add_hook(self._start_rust_runtime, self._stop_rust_runtime)

    def _start_rust_runtime(self) -> None:
        if (
            self.runtime_supervisor is None
            or self._runtime_executable is None
            or self.runtime_address is None
        ):
            raise RuntimeError("Rust runtime configuration is incomplete")
        with correlation_scope(current_correlation_id()):
            pid = self.runtime_supervisor.start(
                self._runtime_executable,
                self.runtime_address,
                runtime_dir=self.runtime_dir,
                log_path=Path(self.config.data_dir).expanduser() / "logs" / "rust-runtime.log",
            )
            self.record_audit("core", "rust_runtime_started", str(pid), "accepted")

    def _stop_rust_runtime(self) -> None:
        if self.runtime_supervisor is None:
            return
        with correlation_scope(current_correlation_id()):
            exit_code = self.runtime_supervisor.stop()
            self.record_audit(
                "core",
                "rust_runtime_stopped",
                "unknown" if exit_code is None else str(exit_code),
                "accepted",
            )

    def rust_health(self) -> dict:
        if self.runtime_supervisor is None or not self.runtime_supervisor.is_running:
            raise RuntimeError("Rust runtime is not running")
        with correlation_scope(current_correlation_id()):
            response = self.runtime_supervisor.health()
            self.record_audit(
                "core",
                "rust_runtime_health_checked",
                response["message_id"],
                "accepted",
            )
            return response


    def collect_telemetry(self) -> list[Evidence]:
        """Collect a bounded read-only snapshot from the supervised Rust runtime."""
        if self.runtime_supervisor is None or not self.runtime_supervisor.is_running:
            raise RuntimeError("Rust runtime is not running")

        correlation_id = current_correlation_id() or new_id()
        with correlation_scope(correlation_id):
            response = self.runtime_supervisor.telemetry_snapshot()
            if response.get("message_type") != "telemetry_snapshot_response":
                raise RuntimeError("Rust runtime did not return a telemetry snapshot")
            events = validate_telemetry_batch(
                response.get("payload"),
                expected_correlation_id=correlation_id,
            )
            evidence_items = [
                self.ingest_evidence(
                    source=event["collector"]["name"],
                    kind=event["event_type"],
                    payload=event,
                )
                for event in events
            ]
            result = "partial" if response["payload"]["truncated"] else "accepted"
            self.record_audit(
                "core",
                "telemetry_batch_collected",
                str(len(evidence_items)),
                result,
            )
            return evidence_items

    def start(self) -> None:
        """Start Core-managed lifecycle hooks; repeated starts are idempotent."""
        if self._closed:
            raise RuntimeError("Core cannot restart after closing an owned store")
        self.service.start()

    def stop(self) -> None:
        """Stop Core-managed resources; externally owned stores remain open."""
        self.service.stop()
        if self._owns_store and self.service.state.lifecycle.value == "stopped":
            self._closed = True

    def ingest_evidence(self, source: str, kind: str, payload: dict) -> Evidence:
        with correlation_scope(current_correlation_id()):
            item = self.evidence.ingest(source, kind, payload)
            if self.store is not None:
                self.store.put_evidence(item)
            normalize(item, self.brain)
            self.record_audit("core", "evidence_ingested", item.id, "accepted")
            return item

    def correlate_evidence(self) -> list:
        correlations = self.correlation.correlate(self.evidence.export())
        for item in correlations:
            if item.left_id in self.brain.entities and item.right_id in self.brain.entities:
                self.brain.relate(item.left_id, item.relation, item.right_id)
        return correlations

    def investigate(self, hypothesis: str, evidence_ids: list[str]):
        with correlation_scope(current_correlation_id()):
            for evidence_id in evidence_ids:
                if self.evidence.get(evidence_id) is None:
                    raise ValueError(f"unknown evidence id: {evidence_id}")
            record = self.reasoning.analyze(evidence_ids, hypothesis)
            investigation = self.investigation.create(new_id())
            investigation.hypotheses.append(hypothesis)
            self.record_audit("core", "investigation_created", investigation.id, "planned")
            return investigation, self.planner.plan(hypothesis), record

    def record_audit(self, actor: str, event: str, target: str, result: str) -> AuditEvent:
        item = AuditEvent.create(actor, event, target, result)
        self.audit.append(item)
        return item

    def status(self) -> str:
        if self.runtime_supervisor is None:
            runtime_status = "not_configured"
        else:
            runtime_status = "running" if self.runtime_supervisor.is_running else "stopped"
        return (
            "DBSARE core initialized; "
            f"lifecycle={self.service.state.lifecycle.value}; "
            f"mode={self.config.mode}; "
            f"rust_runtime={runtime_status}; "
            f"brain={len(self.brain.entities)}; "
            f"evidence={len(self.evidence.items)}; "
            f"memory={len(self.memory.entries)}"
        )
