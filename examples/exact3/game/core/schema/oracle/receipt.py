"""Publish only after all three runs succeeded in this fresh build directory."""
from hashlib import sha256
import json
import os
from pathlib import Path

from toolchain import binaries
from providers import paired
from gauge import gauge
from registered import check_registered
from adapter.data import check_data
from camp import check_camp
from camp_replay import check_history

root = Path(os.environ["SCHEMA_DIR"])
receipt = json.loads(Path("differential.json").read_text())
receipt["rung2"]["mutations"] = json.loads(Path("mutations.json").read_text())
counts = json.loads(Path("integration.json").read_text())
assert all(counts[crate]["passed"] > 0 for crate in ("exact-game-core", "exact-game-drift"))
receipt['registered'] = check_registered(root)
receipt["path_projection"] = paired(root)
receipt["wire_projection"] = gauge(root)
receipt["camp_native"] = {"command": "python3 oracle/camp.py", **check_camp()}
receipt["camp_history"] = {"command": "python3 oracle/camp_replay.py", **check_history()}
receipt["rung2"]["generated"] = json.loads(Path("generated.json").read_text())
receipt["rung2"]["commands"].extend(["python3 oracle/fuzz.py", "rustc oracle/limits.rs with stock and schema_compare"])
receipt["rung2"]["scalar_encode_pairs"] = {
    key: sum(counts.values()) for key, counts in receipt["rung2"]["generated"].items()
    if key.startswith("args_")
}
receipt["rung2"]["limits"] = Path("compare.log").read_text().splitlines()
receipt["rung3"] = {
    "commands": ["python3 oracle/adapter/test.py", "cargo run --offline --locked -p exact-game-core --example schema_effects", "cargo run --offline --locked -p exact-game-core --example schema_limits", "python3 oracle/adapter/data.py"] + [
        "cargo test --offline --locked --no-fail-fast -p "+crate for crate in counts],
    "adapter": "schema resolution, core rebuild, scalar arguments, layout checks, rows, error text and engine predicates",
    "results": counts,
    "calls": json.loads(Path("calls.json").read_text()),
    "row_entry_tests": check_data(),
}
receipt["sha256"] = {name: sha256(Path(name).read_bytes()).hexdigest()
                     for name in ("schema.lsrk", "replay.lsrk", "vectors.txt", "trace.txt", "camp_test.lsrk")}
assert binaries() == receipt["binaries"], "Compiler or checker changed before publication"
(root/"evidence.json").write_text(json.dumps(receipt, indent=2)+"\n")
print("Schema evidence written", counts)
