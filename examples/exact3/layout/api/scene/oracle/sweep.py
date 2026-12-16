"""Sweep each implementation file with kmutate and record what it ran on.

A fault runs the file's quick subset first (--fast: this file's vectors and
tests, oracle/fault.py) and, only if that accepts it, every vector and test
(--run, SCENE_FULL=1). At most 40 faults a file and two jobs. The tables go
to the scratch directory; commit them as mutation-sweeps.tsv and, with a
reason for each survivor, mutation-survivors.tsv. The check verifies their
hashes instead of rerunning the sweep.
"""
import csv
import os
import re
from pathlib import Path
import subprocess
from ledger import FIELDS, hashes


def scan(out, prod, pin, only=None):
    files = [Path(p) for p in Path("SOURCES").read_text().split()]
    suffix = "\n".join(p.read_text() for p in files)
    assert prod.endswith(suffix)
    producers = prod[:-len(suffix)]
    prefix = out / "producers.lsrk"
    prefix.write_text(producers)
    env = dict(os.environ, SCENE_PREFIX=str(prefix), SCENE_BASE=str(out/"scene.lsrk"))
    limit = env.get("SCENE_MUTATION_MAX", "40")
    jobs = env.get("SCENE_MUTATION_JOBS", "2")
    assert int(limit) <= 40 and int(jobs) <= 2
    sweeps, survivors = [], []
    for file in files:
        if only and file.stem not in only:
            continue
        k, inputs = hashes(file, producers)
        fast = f"python3 -B oracle/fault.py {file.stem}"
        full = f"SCENE_FULL=1 python3 -B oracle/fault.py {file.stem}"
        if env.get("SCENE_SHELL_ENV"):
            fast, full = ('. "$SCENE_SHELL_ENV"; ' + c for c in (fast, full))
        report = out / (file.stem + ".tsv")
        report.unlink(missing_ok=True)
        result = subprocess.Popen(["kmutate", file, "--root", ".", "--seed", "1", "--max", limit,
            "--timeout", env.get("SCENE_MUTATION_TIMEOUT", "900"), "--jobs", jobs,
            "--fast", fast, "--run", full, "--out", report], env=env,
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        log = []
        for line in result.stdout:
            print(line, end="", flush=True)
            log.append(line)
        result.wait()
        text = "".join(log)
        tried = re.search(r"(\d+) possible faults, trying (\d+)", text)
        if not report.exists():
            raise subprocess.CalledProcessError(result.returncode, "kmutate")
        with report.open() as f:
            rows = list(csv.DictReader(f, delimiter="\t"))
        assert tried and len(rows) == int(tried[2]) == min(int(limit), int(tried[1])), (tried, len(rows))
        fast_survivors = re.search(r"the whole command ran on the other (\d+)", text)
        lost = [r for r in rows if r["result"] == "SURVIVED"]
        sweeps.append(dict(file=file.name, k_sha256=k, inputs_sha256=inputs, compiler=pin,
            possible=tried[1], tried=len(rows), refused=sum(r["result"] == "refused" for r in rows),
            timeout=sum(r["result"] == "timeout" for r in rows),
            survived_fast=fast_survivors[1] if fast_survivors else "", survived=len(lost)))
        for r in lost:
            survivors.append(dict(file=file.name, line=r["line"], was=r["was"], became=r["became"],
                k_sha256=k, inputs_sha256=inputs, compiler=pin, reason=""))
        print(sweeps[-1], flush=True)
    with (out / "mutation-sweeps.tsv").open("w") as f:
        w = csv.DictWriter(f, fieldnames=FIELDS, delimiter="\t", lineterminator="\n")
        w.writeheader()
        w.writerows(sweeps)
    with (out / "mutation-survivors.tsv").open("w") as f:
        w = csv.DictWriter(f, fieldnames=["file", "line", "was", "became", "k_sha256", "inputs_sha256",
                                          "compiler", "reason"], delimiter="\t", lineterminator="\n")
        w.writeheader()
        w.writerows(survivors)
    print("Sweep tables written to", out)
    return sweeps
