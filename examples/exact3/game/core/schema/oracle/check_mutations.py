"""Reproduce the independent default sample in a separate copy for each fault."""
import csv
import os
from pathlib import Path
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[1]
env = dict(os.environ, SCHEMA_CORE=str(root.parent), PYTHONDONTWRITEBYTECODE="1")
out = Path(tempfile.mkdtemp(dir=env["CARGO_TARGET_DIR"],prefix="schema-audit."))
print(out,flush=True)
files = (root/"join").read_text().splitlines()
wanted = sys.argv[1:] or files
with (root/"mutation-survivors.tsv").open() as stream:
    equivalent = {(r["file"], r["line"], r["was"], r["became"]) for r in csv.DictReader(stream,delimiter="\t")}
for name in wanted:
    assert name in files
    command = f"python3 oracle/audit.py {name}"
    if env.get("LANE_ROOT"):
        command = '. "$LANE_ROOT/lane-env.sh"; '+command
    report = out/(name+".tsv")
    run = subprocess.run(["kmutate", name, "--root", ".", "--run", command, "--out", report],
                         cwd=root,env=env)
    with report.open() as stream:
        entries = list(csv.DictReader(stream, delimiter="\t"))
    assert len(entries)==40
    refused = 0
    for row in entries:
        if row["result"]=="refused":
            refused += 1
        else:
            assert row["result"]=="SURVIVED",row
            assert (name,row["line"],row["was"],row["became"]) in equivalent,row
    if refused == len(entries):
        run.check_returncode()
    print(name, refused, "refused,",len(entries)-refused,"equivalent",flush=True)
