"""Demand changed K readers on the unchanged image. Only Lean runs the variants."""
# @ref LLP 0049.017.011#replacing-the-reader
import json
from pathlib import Path
import subprocess
import sys


def query(body, image=False):
    args = [kit / "laser", "query", "entry", root / "input/trial.lsrk", "--compose", "settle",
            "--providers", "feed,fare,refill", "--symbol-prefix", "elm_", "--json"]
    for src in (trail / "elm/feed.lsrm", body, writer, site / "reg.lsrm",
                site / "revisit.lsrm", site / "settle.lsrm"):
        args.extend(["--body", src])
    if image:
        args.extend(["--require-linked-entries", site / "joint"])
    return subprocess.run(args, capture_output=True, text=True)


def words(data):
    reader, = [p for p in json.loads(data)["procedures"] if p["symbol"] == "_elm_fare"]
    return reader["words"]


kit, root, writer = map(Path, sys.argv[1:])
site = Path.cwd()
trail = Path(__file__).resolve().parent.parent
text = (trail / "vector/fare.lsrm").read_text()
original = words((site / "linked.json").read_text())
print("import ArmBlock\nnamespace Difference")
for name, old, new in [
    ("short", "cmp w2,#4", "cmp w2,#3"),
    ("long", "cmp w2,#16", "cmp w2,#15"),
    ("wrongByte", "movn w5,#255", "movn w5,#254"),
    ("omitted", "add w5,w5,cursor", "add w5,w5,#0"),
]:
    if text.count(old) != 1:
        raise ValueError(old)
    path = site / (name + ".lsrm")
    path.write_text(text.replace(old, new))
    report = query(path)
    report.check_returncode()
    changed = words(report.stdout)
    if len(original) != len(changed):
        raise ValueError("changed declaration length")
    pos, = [i for i, (x, y) in enumerate(zip(original, changed)) if x != y]
    result = query(path, True)
    error = f"query entry: linked _elm_fare differs at word {pos}"
    if result.returncode == 0 or result.stdout or result.stderr.strip() != error:
        raise ValueError((name, result.returncode, result.stderr))
    print(f"-- {name} {error}")
    print(f"def {name} : ArmBlock.Words := {changed}")
print("end Difference")
