"""Run just the mutated module's fixed K vectors on Wasm."""
from pathlib import Path
import os
import re
import subprocess
import sys

entry = Path(sys.argv[1])
tests = re.findall(r"^pub fn (test_cli_\w+)\(\) -> bool:", entry.read_text(), re.M)
assert tests and len(set(tests)) == len(tests)
exports = [arg for test in tests for arg in ("--wasm-export", "laser_" + test)]
subprocess.run([os.environ["LASER"], "build", entry, "--release", "--lean", "--target=wasm32",
                *exports, "-o", "fast.wasm"], check=True)
result = subprocess.check_output(["node", "wasm.js", "fast.wasm", *tests], text=True)
assert result.splitlines() == tests
