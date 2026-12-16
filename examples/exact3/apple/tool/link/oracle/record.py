"""Record a test-only rerun without losing the integrated run's original failures."""
import json
from pathlib import Path

path = Path("evidence.json")
first = json.loads(path.read_bytes())
latest = json.loads(Path("differential.json").read_bytes())
for name in ["compiler", "compiler_pin", "exact3_pin", "rustc", "source_sha256", "host", "rung1"]:
    assert first[name] == latest[name], name
for name in ["crate_vectors", "projected_vectors", "native_version_comparisons", "arms"]:
    assert first["rung2"][name] == latest["rung2"][name], name
assert latest["rung2"]["private"] >= first["rung2"]["private"]
assert all(v["sampled"] == v["refused"] > 0 for v in latest["rung2"]["sweep"].values())
assert "rung3" not in latest
latest["rung3"] = first["rung3"]
latest["integrated_run"] = first.get("integrated_run", {
    "command": "./check.sh",
    "commands": first["commands"],
    "rung2": first["rung2"],
})
latest["rung2_command"] = "./check.sh differential"
path.write_text(json.dumps(latest, indent=2)+"\n")
