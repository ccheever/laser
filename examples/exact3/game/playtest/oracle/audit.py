"""Reproduce the supplemental per-file mutation sample in scratch copies."""
import csv
import os
from pathlib import Path
import subprocess
import sys
import shlex

work = Path(os.environ["WORK"])
rows = []
failed = []
for path in sorted(Path(".").glob("*.lsrk")):
    table = work / (path.name + ".tsv")
    command = f"python3 -B oracle/probe.py {path}"
    if os.environ.get("MUTATION_ENV"):
        command = ". " + shlex.quote(os.environ["MUTATION_ENV"]) + " && " + command
    result = subprocess.run(["kmutate", path, "--root", ".", "--run", command,
                             "--seed", "1", "--max", "4", "--out", table])
    if result.returncode or not table.exists():
        failed.append(path.name)
    if table.exists():
        with table.open() as stream:
            sample = list(csv.DictReader(stream, delimiter="\t"))
        if len(sample) != 4 or any(row["result"] != "refused" for row in sample):
            failed.append(path.name)
        rows.extend(sample)
if failed:
    sys.exit("Review failed samples in " + str(work) + " for " + ", ".join(sorted(set(failed))))
with (work/"independent.tsv").open("w") as stream:
    writer = csv.DictWriter(stream, fieldnames=["file","line","class","was","became","result","source"],
                            delimiter="\t", extrasaction="ignore", lineterminator="\n")
    writer.writeheader()
    writer.writerows(rows)
print(len(rows), "independent faults refused")
