"""Trace entry to local K functions in a separate native replay."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[1]
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "exact3-k" / "reach"
target.mkdir(parents=True, exist_ok=True)
functions = {}
for path in sorted(root.glob("*.lsrk")):
    for name in re.findall(r"^(?:pub )?fn (\w+)\(", path.read_text(), re.M):
        functions[name] = path.name

with tempfile.TemporaryDirectory(dir=target) as tmp:
    work = Path(tmp)
    for entry in (root / "order").read_text().split():
        src = root / (entry + ".lsrk")
        dst = work / src.relative_to(root)
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(src, dst)
    shutil.copyfile(root / "order", work / "order")
    shutil.copytree(root / "oracle", work / "oracle", dirs_exist_ok=True)
    subprocess.run([sys.executable, "-B", "oracle/check.py", "mutate"], cwd=work, check=True)
    d = work / ".mutation"
    # Only this diagnostic copy logs entries. Run the same test driver
    # on the original object above and on the instrumented C below.
    code = (d / "suite.c").read_text()
    def trace(match):
        name = match[1]
        if name not in functions:
            return match[0]
        return match[0] + f'\n    static int entered; if (!entered) {{ entered=1; puts("{name}"); }}'

    pattern = r"^(?:static )?uint32_t laser_(\w+)\([^\n]*\) \{"
    code = re.sub(pattern, trace, code, flags=re.M)
    (d / "trace.c").write_text('#include <stdio.h>\n' + code)
    subprocess.run(["clang", "-O0", "-ffp-contract=off", "trace.c", "main.c",
                    "-lm", "-o", "trace"], cwd=d, check=True)
    seen = set(subprocess.check_output([d / "trace"], text=True, cwd=d).splitlines())
    rows = {name: {"file": file, "entered": name in seen} for name, file in functions.items()}
    (target / (root.name + ".json")).write_text(json.dumps(rows, indent=2) + "\n")
    print(f"{root.name} entered {len(seen & functions.keys())}/{len(functions)} local functions")
    if seen != functions.keys():
        sys.exit("Unreached functions " + str(sorted(functions.keys() - seen)))
