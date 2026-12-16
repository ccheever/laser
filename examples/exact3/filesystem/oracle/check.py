"""Rebuild from the pin. A failed dependent run remains a failed check."""
from concurrent.futures import ThreadPoolExecutor
from threading import Lock
import json
import os
from pathlib import Path
import platform
import re
import shlex
import subprocess
import sys

s = Path(os.environ["TMPDIR"])
pins = os.environ
laser = os.environ["LASER"]
pin = pins["K_PIN"]
evidence = dict(compiler_pin=pin, exact3_pin=pins["EXACT3_PIN"], rustc=subprocess.check_output(["rustc", "--version"], text=True).strip(),
                host=platform.platform(), rungs={str(i): [] for i in [1, 2, 3]})


def compiler_identity():
    return subprocess.check_output([laser, "--version"], text=True).strip()


evidence["compiler_version"] = compiler_identity()
if "git=" + pin not in evidence["compiler_version"].split():
    raise SystemExit("LASER does not match K_PIN")
failed = []
output_lock = Lock()
report_path = Path("evidence.json")


def save():
    with output_lock:
        report_path.write_text(json.dumps(evidence, indent=2) + "\n")


def run(rung, name, args, cwd=Path(".")):
    entry = dict(name=name, cwd=str(cwd), command=shlex.join(str(a) for a in args))
    for k in ("cwd", "command"):
        entry[k] = entry[k].replace(str(s), "$TMPDIR").replace(laser, "$LASER").replace(pins["FS_FIXTURES"], "$FS_FIXTURES")
    path = s / f"check-{name}.log"
    print(f"running {name}", flush=True)
    with path.open("w") as log:
        proc = subprocess.run(args, cwd=cwd, stdout=log, stderr=subprocess.STDOUT)
    entry.update(exit=proc.returncode, log=path.name)
    text = path.read_text(errors="replace")
    matches = re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored", text)
    if matches:
        counts = map(sum, zip(*(map(int, row) for row in matches)))
        entry["passed"], entry["failed"], entry["ignored"] = counts
    for key, pattern in [
        ("nt_tests", r"(\d+) imported NT tests passed"),
        ("nt_controls", r"(\d+) targeted NT mutations rejected"),
        ("nt_jobs", r"(\d+) scripted NT jobs passed"),
        ("nt_names", r"(\d+) NT paths matched pinned Rust"),
        ("nt_live", r"(\d+) live NT jobs passed"),
        ("pin_tests", r"(\d+) imported pin tests passed"),
        ("ordered_completions", r"(\d+) ordered completions matched std::fs"),
        ("imported_walks", r"(\d+) imported Directory walks passed"),
        ("live_batches", r"(\d+) live Directory batches matched"),
        ("inputs_per_entry", r"(\d+) generated inputs per entry"),
        ("visitor_outputs", r"(\d+) visitor outputs verified"),
        ("entries_observed", r"(\d+) K entries observed"),
        ("bypasses_rejected", r"(\d+) adapter bypasses rejected"),
        ("scale_cases", r"(\d+) scale comparisons matched"),
        ("process_cases", r"(\d+) CLI status and stream comparisons matched"),
        ("wasm_tests", r"(\d+) wasm tests passed"),
        ("wasm_receipts", r"(\d+) wasm receipts passed"),
        ("seeded", r"(\d+) kmutate faults,"),
        ("refused", r"kmutate faults, (\d+) refused"),
        ("survived", r"refused, (\d+) survived"),
        ("extra_equivalences", r"(\d+) additional equivalent edits rechecked"),
        ("vendor_files", r"(\d+) files match \d+"),
        ("snapshot", r"files match (\d+)"),
        ("stock_requests", r"(\d+) stock requests verified on"),
        ("vectors", r"(\d+) native vectors matched"),
        ("stable_race_inputs", r"(\d+) distinct race inputs verified on stable fixtures"),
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
    if name == "replay" and not proc.returncode:
        report = json.loads(text)
        result, = report["entries"]
        assert report["test_report_version"] == 2 and report["ok"]
        assert Path(result["path"]) == s / "vectors.lsrk" and result["status"] == "complete"
        assert all(t["status"] == "passed" for t in result["tests"])
        entry["tests"] = report["passed"]
    if name in ("shared", "wasm", "pins"):
        lean = re.search(r"LEAN (\d+)/(\d+)", text)
        if lean:
            entry[name+"_approved"], entry[name+"_sites"] = map(int, lean.groups())
    if name == "build" and not proc.returncode:
        header = (s / "build/fs.h").read_text()
        entry["compiler_git"] = re.search(r"laserc \(git ([0-9a-f]+)\)", header)[1]
        entry["lsri_hash"] = re.search(r"lsri_hash=([0-9a-f]+)", header)[1]
        if not pin.startswith(entry["compiler_git"]):
            failed.append("generated compiler identity differs from pin")
    if name == "scale":
        entry["samples"] = [dict(op=op, size=int(size), rust_s=float(rust), k_s=float(k))
                            for op, size, rust, k in re.findall(
            r"^(\w+) (\d+) Rust and K seconds (\S+) (\S+)$", text, re.M)]
    if name == "decoder":
        by_type = re.search(r"refusals (\[.*\])", text)
        if by_type:
            entry["refusals"] = dict(zip(("json", "index", "base64"), json.loads(by_type[1])))
    if name == "nt":
        lean = re.search(r"(\d+)/(\d+) sites Lean-certified", text)
        if lean:
            entry["sites"] = int(lean[2])
        dll = re.search(r"Win64 DLL sha256 (\w+)", text)
        if dll:
            entry["win64_dll_sha256"] = dll[1]
        entry["skipped"] = re.findall(r"^.*skipped.*$", text, re.M)
    if name == "kmutate":
        saved = re.search(r"^Retained kmutate results (.*)$", text, re.M)
        if saved:
            entry["retained"] = json.loads(saved[1])
        entry["files"] = re.findall(r"^kmutate: .* seeded, .*", text, re.M)
    if proc.returncode:
        failed.append(name)
        entry["failures"] = sorted(re.findall(r"^test (.*?) \.\.\. FAILED$", text, re.M))
        entry["output_tail"] = text[-1000:]
        print(text[-1000:])
    print({k: v for k, v in entry.items() if k not in ("failures", "output_tail", "command", "cwd", "retained")})
    evidence["rungs"][str(rung)].append(entry)
    save()
    return entry


def stage(rung, name):
    return run(rung, name, ["bash", f"oracle/{name}.sh"])


# Refresh just this independent module when adding an export to a
# measured checkout. Keep the prior host, pins and all dependent failures.
nt_only = sys.argv[1:] == ["nt"]
if nt_only:
    previous = json.loads(report_path.read_text()) if report_path.exists() else {}
    if all(previous.get(k) == v for k, v in evidence.items() if k != "rungs"):
        evidence = previous
        evidence["rungs"]["1"] = [r for r in previous["rungs"]["1"] if r["name"] != "nt"]
    else:
        # A standalone check on a different host cannot refresh the main report.
        report_path = s / "nt-evidence.json"

nt = run(1, "nt", ["python3", "-u", "oracle/nt.py"])
if nt_only:
    prior = [n for n in evidence.get("failed_steps", []) if n != "nt"]
    evidence["failed_steps"] = prior + failed
    evidence["passed"] = not evidence["failed_steps"]
    save()
    raise SystemExit(nt["exit"])

run(1, "snapshot", ["python3", "../base/refresh.py", "vendor/base"])
reference = stage(2, "reference")
harvest = stage(2, "harvest")
if harvest["exit"] == 0:
    rows = [json.loads(row) for row in (s / "answers.jsonl").read_text().splitlines()]
    harvest.update(snapshots=sum(1 for r in rows if not r.get("race")),
                   direct_observations=len(json.loads((s / "stock-api.json").read_text())))
stage(2, "slice")
build = stage(1, "build")
verify = run(1, "lean", [laser, "verify", s / "fs.lsrk", "--target=native64", "--lean"])
if not build["exit"]:
    stage(1, "wasm")
    stage(1, "shared")
    stage(2, "walk")
    stage(2, "pins")
    stage(2, "decoder")
    run(2, "process", ["python3", "oracle/process.py"])
if not build["exit"] and not harvest["exit"]:
    run(2, "scale", ["python3", "oracle/scale.py"])
    vectors = run(2, "vectors", ["python3", "oracle/vectors.py"])
    # The two mutation workers use their own copies, never the Cargo overlay.
    pool = ThreadPoolExecutor(max_workers=1)
    faults = pool.submit(run, 2, "kmutate", ["python3", "-u", "oracle/km.py"])
    if not vectors["exit"]:
        tests = run(2, "replay", [laser, "test", s / "vectors.lsrk", "--json", "--native-timeout-ms", "3600000"])
        vectors["fatal_cases"] = len(Path("oracle/fatal.jsonl").read_text().splitlines())
        local_tests = len(re.findall(r"^pub fn test_", (s/"fs.lsrk").read_text(), re.M))
        if tests.get("tests") != harvest["snapshots"] + vectors["fatal_cases"] + local_tests:
            failed.append("incomplete replay")
        run(2, "mutations", ["python3", "oracle/mutate.py"])
    adapter = stage(3, "integrate")
    if not adapter["exit"] and reference.get("passed") and adapter.get("passed"):
        adapter.update(original_tests=reference.get("passed"),
                       extra_api_tests=adapter["passed"] - reference["passed"],
                       matched_direct_observations=harvest["direct_observations"])
        if adapter["passed"] <= reference["passed"]:
            failed.append("incomplete integration")
        run(3, "bypass", ["python3", "-u", "oracle/bypass.py"])
        dep = run(3, "contract", ["env", "TMPDIR=" + pins["FS_FIXTURES"], "cargo", "test", "--offline", "--locked", "-p", "contract",
                                  "--no-fail-fast", "--", "--test-threads=2"], s / "overlay")
        if dep["exit"]:
            stock = stage(3, "stock")
            new = set(dep.get("failures", [])) - set(stock.get("failures", []))
            evidence["dependent_delta"] = dict(only_in_adapter=sorted(new),
                only_in_stock=sorted(set(stock.get("failures", [])) - set(dep.get("failures", []))))
    elif not adapter["exit"]:
        failed.append("incomplete integration")
    faults.result()
    pool.shutdown()
if compiler_identity() != evidence["compiler_version"]:
    failed.append("compiler changed during check")
evidence["failed_steps"] = failed
evidence["passed"] = not failed
save()
if failed:
    raise SystemExit("Failed checks: " + ", ".join(failed))
