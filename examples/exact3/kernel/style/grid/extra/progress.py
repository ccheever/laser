"""Reapply the three stalls with the immediate cursor result as the oracle."""
import json
import os
from pathlib import Path
import runpy
import subprocess
import tempfile

root = Path(__file__).resolve().parents[1]
runner = runpy.run_path(str(root / "oracle/run.py"))
source = runner["code"]()
marker = "@export_abi\nfn test_ks_grid_cursor_progress"
fixture = marker + runner["tests"]().split(marker, 1)[1].split("@export_abi", 1)[0]
changes = [
    ("end", "if i<s.len:\n\t\t\tlet pair=base_scalar", "if i<=s.len:\n\t\t\tlet pair=base_scalar"),
    ("zero", "if n==0 or ks_grid_starts(s:,at: i):", "if false:"),
    ("value", "if number==0: return 0", "if number!=0: return 0"),
]
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as output:
    def run(name, code):
        path = Path(output) / (name + ".lsrk")
        path.write_text(code + "\n" + fixture)
        result = subprocess.run([os.environ["LASER"], "test", path, "--json"],
                                capture_output=True, timeout=60, text=True)
        data = json.loads(result.stdout)
        assert data["arms"] == ["native-o3", "native-asan-ubsan", "pilot"], data
        assert data["passed"] + data["failed"] == 1, data
        assert data["ok"] == (result.returncode == 0) == (name == "control"), data
        print(name, data["passed"], data["failed"])

    run("control", source)
    for name, original, changed in changes:
        assert source.count(original) == 1
        run(name, source.replace(original, changed))
