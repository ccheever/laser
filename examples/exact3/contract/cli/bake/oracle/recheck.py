"""Rerun the survivors of one kmutate log against new boundary tests."""
import csv
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

root = Path.cwd()
os.environ["BAKE_CLI"] = str(root.parent)
tmp = Path(os.environ["CARGO_TARGET_DIR"]) / "cli-bake"
tmp.mkdir(exist_ok=True, parents=True)
os.environ["TMPDIR"] = str(tmp)
with tempfile.TemporaryDirectory(dir=tmp) as path:
    stage = Path(path) / "bake"
    shutil.copytree(root, stage)

    def test():
        return subprocess.run(["./oracle/audit.sh"], cwd=stage, stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT, text=True, timeout=180)

    baseline = test()
    if baseline.returncode:
        raise SystemExit(baseline.stdout)
    print("file", "line", "was", "became", "column", "result", sep="\t")
    seen = set()
    for arg in sys.argv[1:]:
        for row in csv.DictReader(Path(arg).read_text().splitlines(), delimiter="\t", quoting=csv.QUOTE_NONE):
            if row["result"] != "SURVIVED":
                continue
            name, number, before, after = (row[k] for k in ("file", "line", "was", "became"))
            original = (root / name).read_text()
            lines = original.splitlines(keepends=True)
            index = int(number) - 1
            line = lines[index]
            assert line.strip() == row["source"]
            # The log omits the column. Check every possible occurrence.
            for match in re.finditer(re.escape(before), line):
                key = name, number, before, after, match.start() + 1
                if key in seen:
                    continue
                seen.add(key)
                lines[index] = line[:match.start()] + after + line[match.end():]
                (stage / name).write_text("".join(lines))
                check = test()
                (stage / name).write_text(original)
                if not check.returncode:
                    status = "SURVIVED"
                elif "AssertionError" in check.stdout or "RuntimeError" in check.stdout:
                    status = "refused"
                elif "TimeoutExpired" in check.stdout:
                    status = "node-timeout"
                else:
                    status = "build-error"
                print(*key, status, sep="\t", flush=True)
