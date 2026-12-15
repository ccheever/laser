"""Publish only after all three runs succeeded in this fresh build directory."""
from hashlib import sha256
import json
import os
from pathlib import Path

from adapter.data import check_data
from camp import check_camp
from camp_replay import check_history

root = Path(os.environ["SCHEMA_DIR"])
receipt = json.loads(Path("differential.json").read_text())
receipt["rung2"]["mutations"] = json.loads(Path("mutations.json").read_text())
counts = json.loads(Path("integration.json").read_text())
assert all(counts[crate]["passed"] > 0 for crate in ("exact-game-core", "exact-game-drift"))
receipt["camp_native"] = {"command": "python3 oracle/camp.py", **check_camp()}
receipt["camp_history"] = {"command": "python3 oracle/camp_replay.py", **check_history()}
receipt["rung3"] = {
    "commands": ["python3 oracle/adapter/overlay.py", "python3 oracle/adapter/data.py"] + [
        "cargo test --offline --locked --no-fail-fast -p "+crate for crate in counts],
    "adapter": "schema resolution, layout checks, rows, error text and engine predicates",
    "results": counts,
    "row_entry_tests": check_data(),
}
receipt["sha256"] = {name: sha256(Path(name).read_bytes()).hexdigest()
                     for name in ("schema.lsrk", "replay.lsrk", "vectors.txt", "trace.txt", "camp_test.lsrk")}
(root/"evidence.json").write_text(json.dumps(receipt, indent=2)+"\n")
print("Schema evidence written", counts)
