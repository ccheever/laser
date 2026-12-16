"""Reproduce the independent default sample in a separate copy for each fault."""
import csv
import os
from pathlib import Path
import re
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
    if env.get("SCHEMA_AUDIT_ENV"):
        command = '. "$SCHEMA_AUDIT_ENV"; '+command
    report = out/(name+".tsv")
    limit = "100" if name == "resource.lsrk" else "40"
    run = subprocess.run(["kmutate", name, "--max", limit, "--root", ".", "--run", command, "--out", report],
                         cwd=root,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    print(run.stdout,flush=True)
    if not report.exists():
        run.check_returncode()
        raise RuntimeError(f"No report for {name}")
    with report.open() as stream:
        entries = list(csv.DictReader(stream, delimiter="\t"))
    summary = re.search(r"(\d+) seeded, (\d+) refused, (\d+) timed out, (\d+) SURVIVED",run.stdout)
    assert summary and entries and len(entries)==int(summary[1]) and int(summary[3])==0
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
