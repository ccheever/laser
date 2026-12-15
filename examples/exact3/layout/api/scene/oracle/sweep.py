"""Reproduce the supplemental kmutate sample without changing any checkout."""
from collections import Counter
import csv
import os
import re
from pathlib import Path
import subprocess


def key(row):
    return tuple(row[k] for k in ("file", "line", "was", "became"))


def scan(out, prod):
    files = [Path(p) for p in Path("SOURCES").read_text().split()]
    suffix = "\n".join(p.read_text() for p in files)
    assert prod.endswith(suffix)
    prefix = out / "producers.lsrk"
    prefix.write_text(prod[:-len(suffix)])
    env = dict(os.environ, SCENE_PREFIX=str(prefix), SCENE_BASE=str(out/"scene.lsrk"))
    with open("mutation-survivors.tsv") as f:
        documented = Counter(map(key, csv.DictReader(f, delimiter="\t")))
    accepted = Counter()
    counts = {}
    for file in files:
        command = f"python3 -B oracle/fault.py {file.stem}"
        if env.get("SCENE_SHELL_ENV"):
            command = '. "$SCENE_SHELL_ENV"; ' + command
        report = out / (file.stem + ".tsv")
        report.unlink(missing_ok=True)
        limit = env.get("SCENE_MUTATION_MAX", "40")
        result = subprocess.Popen(["kmutate", file, "--root", ".", "--seed", "1",
            "--max", limit, "--jobs", env.get("SCENE_MUTATION_JOBS","1"), "--run", command, "--out", report], env=env,
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        log = []
        for line in result.stdout:
            print(line, end="", flush=True)
            log.append(line)
        result.wait()
        tried = re.search(r"(\d+) possible faults, trying (\d+)", "".join(log))
        if not report.exists():
            raise subprocess.CalledProcessError(result.returncode, "kmutate")
        with report.open() as f:
            rows = list(csv.DictReader(f, delimiter="\t"))
        assert tried and len(rows) == int(tried[2]) == min(int(limit), int(tried[1])), (tried, len(rows))
        counts[file.name] = dict(possible=int(tried[1]), tried=len(rows),
            survived=sum(r["result"] == "SURVIVED" for r in rows))
        assert all(r["result"] in {"SURVIVED", "refused"} for r in rows)
        accepted.update(key(r) for r in rows if r["result"] == "SURVIVED")
        print(report, flush=True)
    assert not accepted - documented, accepted - documented
    return counts
