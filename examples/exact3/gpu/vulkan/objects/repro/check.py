"""Stage the five external boundaries without a device or a Rust build."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

group = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(group.parent / "oracle"))
import laser_report

out = Path(os.environ["CARGO_TARGET_DIR"]) / "vulkan_objects_repro"
out.mkdir(exist_ok=True)
for path in [group.parent / "shared.lsrk", *(group.parent / "shared").glob("*.lsrk"),
             *(group.parent / "vendor/device/shared").glob("*.lsrk")]:
    shutil.copyfile(path, out / path.name)
sources = {
    "resources": [],
    "legacy": [],
    "ffi_resources": ["objects", "refusal", "memory"],
    "lifetimes": [],
    "repair_tests": ["cache"],
}
for name, providers in sources.items():
    text = [*(group / (p + ".lsrk") for p in providers), group / "repro" / (name + ".lsrk")]
    lines = "\n".join(p.read_text() for p in text).splitlines()
    if "memory" in providers:
        owner = (group / "ownership.lsrk").read_text()
        start = owner.index("fn gv_objects_observe(")
        lines.extend(owner[start:owner.index("\n\n", start)].splitlines())
    lines.sort(key=lambda line: not line.startswith("from "))
    path = out / (name + ".lsrk")
    path.write_text("\n".join(lines) + "\n")
    cmd = [os.environ["LASER"], "test", str(path), "--json"]
    result = json.loads(subprocess.check_output(cmd, cwd=out))
    laser_report.check(result, str(path))
    print(name, result["passed"], result["arms"], flush=True)
