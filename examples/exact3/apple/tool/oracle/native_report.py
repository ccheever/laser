"""Read each requested Laser test entry, including invalidated executions."""
import json
from pathlib import Path
import subprocess


FLAGS = ["--json", "--native-timeout-ms", "3600000"]


def command(filename):
    return " ".join(["laser", "test", filename, *FLAGS])


def validate(report, status, filename, count=None, seed=None):
    entries = report.get("entries", [])
    if report.get("test_report_version") != 2 or [e["path"] for e in entries] != [filename]:
        raise ValueError(f"wrong Laser test entries for {filename}")
    entry = entries[0]
    if entry["status"] != "complete" or entry["error"] or report["entry_errors"]:
        raise ValueError(f"{filename} {entry['status']}: {entry['error']}")
    tests = entry["tests"]
    if not tests or (count is not None and len(tests) != count):
        raise ValueError(f"{filename} ran {len(tests)} tests, expected {count}")
    if set(report["arms"]) != {"native-o3", "native-asan-ubsan", "pilot"}:
        raise ValueError(f"incomplete parity check in {filename}")
    failed = [t["name"] for t in tests if t["status"] == "failed"]
    if (any(t["status"] not in ("passed", "failed") for t in tests)
            or report["failed"] != len(failed) or report["passed"] + len(failed) != len(tests)):
        raise ValueError(f"inconsistent test outcomes in {filename}")
    if seed is not None:
        hits = sum(name.startswith(seed) for name in failed)
        if status != 1 or report["ok"] or not hits:
            raise ValueError(f"{filename} did not reject the injected fault in {seed}")
        return hits
    if status or not report["ok"] or failed:
        raise ValueError(f"{filename} exit {status}, failed {failed[:10]}")
    return report["passed"]


def run(folder, env, filename, count=None, *, seed=None, log="native.log"):
    folder = Path(folder)
    for attempt in range(2):
        result = subprocess.run([env["LASER"], "test", filename, *FLAGS],
                                cwd=folder, env=env, text=True, capture_output=True)
        (folder / log).write_text(result.stdout)
        (folder / (log + ".stderr")).write_text(result.stderr)
        try:
            report = json.loads(result.stdout)
        except ValueError as exc:
            raise RuntimeError(f"{filename}: {result.stderr[:900]} {result.stdout[:300]}") from exc
        if attempt == 0 and any(e["status"] == "invalidated" for e in report.get("entries", [])):
            (folder / (log + ".invalidated")).write_text(result.stdout)
            print("Retrying invalidated entry", filename, flush=True)
            continue
        return validate(report, result.returncode, filename, count, seed)
