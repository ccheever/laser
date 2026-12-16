"""Replay the shared imports in publication order, joining all prior tests."""
import csv
import hashlib
import json
import os
from pathlib import Path
from laser_test import report as test_report
import platform
import shutil
import subprocess

from groups import combine

shared = Path("shared")
tmp = Path(os.environ["TMPDIR"]) / "prefixes"
tmp.mkdir(exist_ok=True)
laser = os.environ["LASER"]
env = dict(compiler=os.environ["K_PIN"], rust=os.environ["EXACT3_PIN"],
           host=platform.platform(), rustc=subprocess.check_output(["rustc", "--version"], text=True).strip())
with (shared / "catalog.tsv").open() as f:
    catalog = list(csv.DictReader(f, delimiter="\t"))
entry = tmp / "imports.lsrk"
wasm = tmp / "imports.wasm"
digest = hashlib.sha256()
parts = []
checks = {}
cases = 0


def stage(path):
    digest.update(hashlib.sha256(path.read_bytes()).digest())
    shutil.copyfile(path, tmp / path.name)


stage(Path("types.lsrk"))
for item in [dict(module="text", seam="OwnedText")] + catalog:
    key = item["module"]
    stage(shared / (key + ".lsrk"))
    tests = shared if key == "text" else shared / "tests"
    parts.append((tests / (key + "_test.lsrk")).read_text())
    entry.write_text(combine(parts))
    result = test_report(subprocess.check_output([laser, "test", entry, "--json"]), entry)
    assert result["ok"] and not result["fuel_exhausted"]
    assert set(result["arms"]) == {"pilot", "native-o3", "native-asan-ubsan"}
    subprocess.run([laser, "build", entry, "--release", "--lean", "--target=wasm32",
                    "-o", wasm], check=True, stdout=subprocess.DEVNULL)
    n = int(subprocess.check_output(["node", "oracle/wasm.js", wasm]))
    assert n == result["passed"] > cases
    cases = n
    digest.update(hashlib.sha256(entry.read_bytes()).digest())
    checks[item["seam"]] = dict(inputs=digest.hexdigest(), per_arm=cases, wasm=n)
    print(key, cases, n, flush=True)
data = dict(**env, arms=result["arms"], checks=checks)
(shared / "prefixes.json").write_text(json.dumps(data, indent=2) + "\n")
