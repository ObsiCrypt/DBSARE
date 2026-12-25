"""Cross-platform process health; does not imply policy authorization."""
from datetime import datetime,timezone
import platform
import sys

def report() -> dict:
    return {
        "schema":"dbsare.health","schema_version":1,
        "status":"healthy","liveness":True,"readiness":True,
        "checked_at":datetime.now(timezone.utc).isoformat(),
        "runtime":{"python":sys.version.split()[0]},
        "platform":{"system":platform.system().lower(),"release":platform.release(),"architecture":platform.machine()},
        "components":{},
        "limitations":["process-level health only; native telemetry is not validated"],
    }
