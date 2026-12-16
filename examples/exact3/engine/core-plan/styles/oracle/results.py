"""Combine a checked production build and the separately linked test adapter."""
import json
from pathlib import Path

evidence=Path("evidence.json")
data=json.loads(evidence.read_text())
adapter=json.loads(Path("integration.json").read_text())
for field in ("host","compiler","exact3","rustc"):
    assert data[field]==adapter[field],field
assert "failure" not in data and "failure" not in adapter
assert not data["rungs"]["3"]
assert len(adapter["rungs"]["3"])==4 and len(adapter["rungs"]["1"])==1
probes=json.loads(Path("probes.json").read_text())
for field in ("host","compiler","exact3","rustc","source_sha256"):
    assert data[field]==probes[field],field
direct=probes["direct_controls"]
assert all(r["refused"] for r in direct.values())
assert set(adapter["not_exercised"])<=set(direct),adapter["not_exercised"]
assert adapter["adapter_entries"]==len(set(direct)|set(adapter["controls"]))
data["direct_controls"]=direct
data["probe_sha256"]=probes["probe_sha256"]
data["probe_commands"]=probes["rungs"]["2"]
data["rungs"]["3"]=adapter["rungs"]["3"]
data["adapter_build"]=adapter["rungs"]["1"][0]
data["adapter_source_sha256"]=adapter["source_sha256"]
for field in ("census","matches_stock","integration_ok","controls","not_exercised",
              "adapter_entries","bypasses_refused","parity_ok"):
    data[field]=adapter[field]
evidence.write_text(json.dumps(data,indent=2)+"\n")
if not data["parity_ok"]:
    raise SystemExit("Integration diverged from stock or a bypass survived")
