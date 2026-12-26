"""Defensive investigation state machine."""
from dataclasses import dataclass, field


@dataclass
class Investigation:
    id: str
    state: str = "created"
    hypotheses: list[str] = field(default_factory=list)
    findings: list[str] = field(default_factory=list)


class InvestigationEngine:
    STATES = ("created", "collecting", "analyzing", "validated", "reported", "closed")
    TRANSITIONS = {
        "created": {"collecting", "closed"},
        "collecting": {"analyzing", "closed"},
        "analyzing": {"collecting", "validated", "closed"},
        "validated": {"analyzing", "reported", "closed"},
        "reported": {"closed"},
        "closed": set(),
    }

    def __init__(self) -> None:
        self.active: dict[str, Investigation] = {}

    def create(self, investigation_id: str) -> Investigation:
        if not investigation_id or investigation_id in self.active:
            raise ValueError("investigation id must be non-empty and unique")
        inv = Investigation(investigation_id)
        self.active[inv.id] = inv
        return inv

    def transition(self, investigation_id: str, state: str) -> Investigation:
        if state not in self.STATES:
            raise ValueError("invalid investigation state")
        inv = self.active[investigation_id]
        if state not in self.TRANSITIONS[inv.state]:
            raise ValueError(f"invalid investigation transition: {inv.state} -> {state}")
        inv.state = state
        return inv

    def summary(self) -> str:
        return f"active_investigations={len(self.active)}"
