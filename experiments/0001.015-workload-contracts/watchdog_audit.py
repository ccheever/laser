#!/usr/bin/env python3
"""Exercise each lane's own timeout and reap path with a deliberately stuck child."""
import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import signal
import sys


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--lane", required=True,
                        choices=["capture_release", "reentrant_publication"])
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    base = Path(__file__).resolve().parent
    lane = base / args.lane
    # Reserve evidence before the controlled fault. The child cannot spawn others.
    with args.output.open("x") as output:
        sys.path.insert(0, str(lane))
        spec = importlib.util.spec_from_file_location("audited_lane", lane / "run.py")
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        command = [sys.executable, "-c", "import threading; threading.Event().wait()"]
        if args.lane == "capture_release":
            records = []
            record = module.launch(command, 0.25, records, dict(os.environ))
            code = record["exit"]
        else:
            processes = module.Processes()
            record = processes.run(command, timeout=0.25)
            code = record["returncode"]
        try:
            os.waitpid(record["pid"], os.WNOHANG)
            reaped = False
        except ChildProcessError:
            reaped = True
        passed = record["timed_out"] and code == -signal.SIGKILL and reaped
        result = {"lane": args.lane, "audit_pid": os.getpid(), "child": record,
                  "already_reaped": reaped, "passed": passed,
                  "source_sha256": {str(p.relative_to(base)): hashlib.sha256(p.read_bytes()).hexdigest()
                                    for p in [Path(__file__), base / "run_followups.py", lane / "run.py"]}}
        json.dump(result, output, indent=2)
        output.write("\n")
    print(json.dumps({"lane": args.lane, "watchdog_audit_passed": passed}))
    return 0 if passed else 1


if __name__ == "__main__":
    raise SystemExit(main())
