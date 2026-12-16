"""Run from selection. Exercise only the boundary up to the missing host observations."""
import json
import os
from pathlib import Path
import sys
import tempfile

here = Path(__file__).parent
sys.path.insert(0, str(Path("../oracle").resolve()))
import native_report

def run():
    reports = json.loads(Path("../clock-archive.json").read_text())
    for mode in ("reference", "linked"):
        output = reports[mode]["failure_output"]
        for name in ("clockless-vector", "clockless-image-list"):
            lines = [line for line in output.splitlines() if line.startswith(name + ": ")]
            if len(lines) != 1 or not lines[0].endswith(": []"):
                raise ValueError("refresh clock observations")
    base = Path("../vendor/base/text.lsrk").read_text()
    rows = Path("rows.lsrk").read_text()
    keys = Path("wire_registry.lsrk").read_text().split("// Convert declaration")[0]
    program = ["const PLAN_NONE: u32=4294967295", base[:base.index("// Exclusive field")],
               rows, keys, *(p.read_text() for p in sorted(here.glob("*.lsrk")))]
    env = os.environ.copy()
    if env.get("AT_SDKROOT"):
        env["SDKROOT"] = env["AT_SDKROOT"]
    with tempfile.TemporaryDirectory(dir=env["AT_WORK"]) as folder:
        (Path(folder)/"host_test.lsrk").write_text("\n".join(program))
        return native_report.run(folder, env, "host_test.lsrk", 2)

if __name__ == "__main__":
    print("Host boundary checks", run())
