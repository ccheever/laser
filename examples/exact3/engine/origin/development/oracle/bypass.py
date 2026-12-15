"""Seed a correct Rust answer in place of each of the five K entry calls."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

work = Path(os.environ["EOD_ABI"])
tree = work / "tree"
lib = tree / "engine/origin/development/src/lib.rs"
original = Path("oracle/adapter/lib.rs").read_text()
assert lib.read_text() == original
path = Path("evidence.json")
evidence = json.loads(path.read_text())
attempt = evidence.get("integration_attempt") or evidence["rungs"]["3"]
expected = set(attempt["oracle"]["completed_native_calls"])
cargo = attempt["oracle"]["command"].split()
data = Path("oracle/vectors.tsv").read_text()
bypasses = {
    "eod_compiled": "EOD_ADMIT_OPEN",
    "eod_compiled_selected": "EOD_DIRECTORY",
    "eod_compiled_with_application": "if authored { EOD_TEST_DIRECTORY } else { EOD_DIRECTORY }",
    "eod_style_trace": "EOD_READ",
    "eod_application_style_trace": "EOD_READ",
}
refused = []
try:
    for name, answer in bypasses.items():
        arg = "authored" if name == "eod_compiled_with_application" else ""
        call = f"k::{name}({arg}).unwrap()"
        assert original.count(call) == 1
        lib.write_text(original.replace(call, answer))
        with tempfile.TemporaryDirectory(dir=work) as calls:
            actual = subprocess.check_output(cargo, cwd=tree, text=True,
                                             env=dict(os.environ, EOD_CALLS=calls))
            assert actual == data
            seen = {file.name for file in Path(calls).iterdir()}
            assert seen == expected - {name} and seen != expected, (name, seen)
            refused.append(name)
            print("Missing native call detected", name, flush=True)
finally:
    lib.write_text(original)
attempt["entry_bypasses_refused"] = refused
path.write_text(json.dumps(evidence, indent=2) + "\n")
