"""Rebuild from the pin. A failed dependent run remains a failed check."""
import json
import os
from pathlib import Path
import platform
import re
import shlex
import subprocess

s = Path(os.environ["TMPDIR"])
pins = Path(os.environ["KPORT"])
laser = os.environ["LASER"]
pin = (pins / "compiler-pin").read_text().strip()
evidence = dict(compiler_pin=pin, exact3_pin=(pins / "exact3-pin").read_text().strip(),
                host=platform.platform(), rungs={str(i): [] for i in [1, 2, 3]})
failed = []


def save():
    Path("evidence.json").write_text(json.dumps(evidence, indent=2) + "\n")


def run(rung, name, args, cwd=Path(".")):
    entry = dict(name=name, cwd=str(cwd), command=shlex.join(str(a) for a in args))
    path = s / f"check-{name}.log"
    print("running", name, flush=True)
    with path.open("w") as log:
        proc = subprocess.run(args, cwd=cwd, stdout=log, stderr=subprocess.STDOUT)
    entry.update(exit=proc.returncode, log=path.name)
    text = path.read_text(errors="replace")
    matches = re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored", text)
    if matches:
        counts = map(sum, zip(*(map(int, row) for row in matches)))
        entry["passed"], entry["failed"], entry["ignored"] = counts
    for key, pattern in [
        ("vectors", r"(\d+) native vectors matched"),
        ("tests", r"(\d+)/\d+ passed \(Native"),
        ("mutations_refused", r"(\d+) mutations rejected"),
        ("guard", r"(\d+) matched put decisions"),
        ("approved", r"(\d+)/\d+ CheckIr sites approved"),
        ("residual", r"(\d+) residual, output writes completed"),
        ("verified_sites", r"(\d+)/\d+ sites Lean-certified"),
    ]:
        match = re.search(pattern, text)
        if match:
            entry[key] = int(match[1])
    if proc.returncode:
        failed.append(name)
        entry["failures"] = sorted(re.findall(r"^test (.*?) \.\.\. FAILED$", text, re.M))
        entry["output_tail"] = text[-1000:]
        print(text[-1000:])
    print({k: v for k, v in entry.items() if k not in ("failures", "output_tail", "command", "cwd")})
    evidence["rungs"][str(rung)].append(entry)
    save()
    return entry


def stage(rung, name):
    return run(rung, name, ["bash", f"oracle/{name}.sh"])


reference = stage(2, "reference")
harvest = stage(2, "harvest")
if harvest["exit"] == 0:
    rows = [json.loads(row) for row in (s / "answers.jsonl").read_text().splitlines()]
    harvest.update(race_observations=sum(1 for r in rows if r.get("race")),
                   snapshots=sum(1 for r in rows if not r.get("race")),
                   direct_observations=len(json.loads((s / "stock-api.json").read_text())))
stage(2, "slice")
build = stage(1, "build")
verify = run(1, "lean", [laser, "verify", s / "fs.lsrk", "--target=native64", "--lean"])
if not build["exit"] and not harvest["exit"]:
    vectors = run(2, "vectors", ["python3", "oracle/vectors.py"])
    if not vectors["exit"]:
        tests = run(2, "replay", [laser, "test", s / "vectors.lsrk"])
        vectors["fatal_cases"] = len(Path("oracle/fatal.jsonl").read_text().splitlines())
        if tests.get("tests") != harvest["snapshots"] + vectors["fatal_cases"] + 5:
            failed.append("incomplete replay")
        run(2, "mutations", ["python3", "oracle/mutate.py"])
    adapter = stage(3, "integrate")
    if not adapter["exit"]:
        adapter.update(original_tests=18, extra_api_tests=1,
                       matched_direct_observations=harvest["direct_observations"])
        dep = run(3, "contract", ["cargo", "test", "--offline", "--locked", "-p", "contract",
                                  "--no-fail-fast", "--", "--test-threads=2"], s / "overlay")
        if dep["exit"]:
            stock = stage(3, "stock")
            new = set(dep.get("failures", [])) - set(stock.get("failures", []))
            evidence["dependent_delta"] = dict(only_in_adapter=sorted(new),
                only_in_stock=sorted(set(stock.get("failures", [])) - set(dep.get("failures", []))))
if pin != (pins / "compiler-pin").read_text().strip():
    failed.append("compiler pin changed during check")
evidence["failed_steps"] = failed
evidence["passed"] = not failed
save()
if failed:
    raise SystemExit("Failed checks: " + ", ".join(failed))
