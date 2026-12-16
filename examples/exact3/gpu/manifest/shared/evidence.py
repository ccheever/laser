import hashlib
import json
import os
from pathlib import Path
import re
import subprocess

directory = Path(os.environ["VK_DIR"])
def proof(name):
    log = (directory / f"{name}.log").read_text()
    ok, total = map(int, re.search(r"LEAN (\d+)/(\d+)", log).groups())
    return dict(approved=ok, total=total, residual=total-ok)

report = json.loads((directory / "consumer.test.json").read_text())
assert report["ok"] and report["entries"][0]["status"] == "complete"
assert "Wasm shader suite passed" in (directory / "node.log").read_text()
result = {
    "command": "bash shared/check.sh",
    "compiler_pin": os.environ["K_PIN"],
    "rust_pin": os.environ["EXACT3_PIN"],
    "rustc": subprocess.check_output(["rustc", "--version"], text=True).strip(),
    "sha256": {name: hashlib.sha256((directory / name).read_bytes()).hexdigest()
               for name in ["gm.lsrk", "baked_vulkan.lsrk", "consumer.lsrk"]},
    "arms": report["arms"],
    "tests": [t["name"] for t in report["entries"][0]["tests"] if t["status"] == "passed"],
    "native64": proof("native"),
    "wasm32": proof("wasm"),
    "wasm_suite": "passed",
}
assert len(result["tests"]) == report["passed"] > 0
(directory / "evidence.json").write_text(json.dumps(result, indent=2) + "\n")
