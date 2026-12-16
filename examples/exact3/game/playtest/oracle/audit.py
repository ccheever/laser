"""Run kmutate in scratch copies and retain the sampled faults without timings."""
import csv
import os
from pathlib import Path
import re
import shlex
import subprocess
import sys

work = Path(os.environ["WORK"])
paths = sorted(set(map(Path, sys.argv[1:])))
if not paths or not set(paths) <= set(Path(".").glob("*.lsrk")):
    sys.exit("Specify the changed implementation files, e.g. ./check.sh audit queue.lsrk")
rows = []
failed = []
with open("mutation-survivors.tsv") as stream:
    equivalent = {(r["file"], r["line"], r["was"], r["became"])
                  for r in csv.DictReader(stream, delimiter="\t") if r["reason"].strip()}
for path in paths:
    table = work / (path.stem + ".tsv")
    command = f"python3 -B oracle/probe.py {path}"
    if os.environ.get("MUTATION_ENV"):
        command = ". " + shlex.quote(os.environ["MUTATION_ENV"]) + " && " + command
    options = ["--jobs", "2", "--max", "40", "--fast", command]
    result = subprocess.run(["kmutate", path, "--root", ".", "--run", command + " --full",
                             "--seed", "1", *options, "--out", table],
                            text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    print(result.stdout, end="", flush=True)
    control = re.search(r"trying (\d+); unchanged copy passed", result.stdout)
    if not control or not table.exists():
        failed.append(path.name)
        continue
    with table.open() as stream:
        sample = list(csv.DictReader(stream, delimiter="\t"))
    if not sample or len(sample) != int(control[1]):
        failed.append(path.name)
    survived = [r for r in sample if r["result"] == "SURVIVED"]
    if result.returncode != int(bool(survived)) or any(
            r["result"] not in ("refused", "SURVIVED") for r in sample):
        failed.append(path.name)
    for r in survived:
        if (r["file"], r["line"], r["was"], r["became"]) not in equivalent:
            failed.append(path.name)
    rows.extend(sample)
if failed:
    sys.exit("Review failed samples in " + str(work) + " for " + ", ".join(sorted(set(failed))))
with (work / "review.tsv").open("w") as stream:
    writer = csv.DictWriter(stream, fieldnames=["file","line","class","was","became","result","source"],
                            delimiter="\t", extrasaction="ignore", lineterminator="\n")
    writer.writeheader()
    writer.writerows(rows)
print(sum(r["result"]=="refused" for r in rows), "of", len(rows), "independent faults refused")
from named import sweep
sweep(paths)
