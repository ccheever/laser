#!/usr/bin/env python3
"""Check this package sequentially, using existing dependencies without building them.

The Lake build scheduler can run independent Lean jobs concurrently. This pilot
uses direct Lean invocations under Lake's discovered environment instead.
@ref LLP 0002.003#31-the-theorem-and-its-trusted-base — check proof objects and their reported axioms.
"""
import ctypes
import argparse
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import re
import resource
import subprocess
import sys
import tempfile
import time


ROOT = Path(__file__).resolve().parents[1]
PACKAGE = ROOT / "validator-layout"
MODULES = ["Certificate", "Checker", "Partition", "Artifact", "Control", "Simulation", "Paths",
           "CheckedControl", "MemoryRelation", "RegisterRelation", "Ordinary", "FrameRegister", "AddressMemory",
           "AddressRules", "UseChecker", "UseCertificate", "FrameGuards", "StaticUseGuards", "PoolGuard", "IndexedRules",
           "LiveSlots", "LiveRules", "SourceGuards", "HomeGuards", "ImageMemory", "SafetyFrames", "CheckedAddress", "PCRelation", "CheckedConditions", "Progress", "Bounds", "ControlFlow", "DeletedStep", "InsertedStep",
           "Composition", "Obstructions", "UseObstructions", "BoundsTests", "Tests",
           "V2Boundary", "V2HomeBoundary", "Audit"]
ALLOWED = {"propext", "Classical.choice", "Quot.sound"}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--lean-file", type=Path, action="append", help="check a generated file instead of library modules")
    parser.add_argument("--timeout", type=float, default=120, help="wall seconds per Lean child")
    args = parser.parse_args()
    probe = subprocess.run(["lake", "--offline", "env", "python3", "-c",
                            "import json,os,shutil; print(json.dumps(dict(lean=shutil.which('lean'), "
                            "path=os.environ.get('LEAN_PATH',''), src=os.environ.get('LEAN_SRC_PATH',''))))"],
                           cwd=PACKAGE, capture_output=True, text=True, check=True)
    setup = json.loads(probe.stdout)
    env = dict(os.environ, LEAN_PATH=setup["path"], LEAN_SRC_PATH=setup["src"])
    raw = ROOT / "raw/layoutpf"
    raw.mkdir(parents=True, exist_ok=True)
    logs = Path(tempfile.mkdtemp(prefix="verify-", dir=raw))
    output = PACKAGE / ".lake/build/lib/lean/Layout"
    output.mkdir(parents=True, exist_ok=True)
    libproc = None
    if sys.platform == "darwin":
        libproc = ctypes.CDLL("/usr/lib/libproc.dylib")
        libproc.proc_pidinfo.argtypes = [ctypes.c_int, ctypes.c_int, ctypes.c_uint64,
                                       ctypes.c_void_p, ctypes.c_int]
    rows, failures, audited = [], [], 0
    targets = [(path.stem, str((ROOT / path).resolve()), logs / (path.stem+".olean"))
               for path in args.lean_file] if args.lean_file else [
                   (module, "Layout/"+module+".lean", output / (module+".olean")) for module in MODULES]
    for module, source, artifact in targets:
        command = [setup["lean"], "-M", "30000", "-j", "1"]
        if not args.lean_file:
            command += ["-o", str(artifact)]
        command += [source]
        start = datetime.now(timezone.utc).isoformat()
        clock = time.monotonic()
        child = subprocess.Popen(command, cwd=PACKAGE, env=env,
                                 stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        peak, stopped = 0, None
        while True:
            if libproc:
                info = ctypes.create_string_buffer(96)
                if libproc.proc_pidinfo(child.pid, 4, 0, info, 96):
                    peak = max(peak, int.from_bytes(info.raw[8:16], sys.byteorder))
            if peak > 38_000_000_000:
                stopped = "38 GB RSS guard"
            if time.monotonic()-clock > args.timeout:
                stopped = f"{args.timeout:g}-second module cap"
            if stopped:
                child.terminate()
                try:
                    stdout, _ = child.communicate(timeout=5)
                except subprocess.TimeoutExpired:
                    child.kill()
                    stdout, _ = child.communicate()
                break
            try:
                stdout, _ = child.communicate(timeout=0.1)
                break
            except subprocess.TimeoutExpired:
                continue
        peak = max(peak, resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)
        (logs / (module + ".log")).write_text(stdout)
        row = dict(module=module, pid=child.pid, command=command, start=start,
                   end=datetime.now(timezone.utc).isoformat(), seconds=time.monotonic()-clock,
                   peakRssBytes=peak, status=child.returncode, stopped=stopped)
        rows.append(row)
        if child.returncode or stopped:
            failures.append(module)
            print(stdout[-5000:])
        elif args.lean_file:
            print(stdout[-5000:])
        if module == "Audit" and not child.returncode:
            for name, names in re.findall(r"'([^']+)' depends on axioms: \[([^]]*)\]", stdout):
                used = set(filter(None, re.split(r"[,\s]+", names)))
                if not used <= ALLOWED:
                    failures.append("axioms:" + name)
                audited += 1
            audited += len(re.findall(r"'([^']+)' does not depend on any axioms", stdout))
        print(f"{module}: {'FAIL' if child.returncode or stopped else 'PASS'} "
              f"{row['seconds']:.3f}s RSS≤{peak/1e9:.3f}GB", flush=True)
    if not args.lean_file:
        expected = len(re.findall(r"^#print axioms ", (PACKAGE / "Layout/Audit.lean").read_text(), re.M))
        if audited != expected:
            failures.append(f"axiom reports: expected {expected}, received {audited}")
    summary = dict(modules=len(rows), auditedTheorems=audited, failures=failures, runs=rows)
    (logs / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(f"{len(rows)} modules; {audited} axiom reports; {len(failures)} failures; logs: {logs}")
    return bool(failures)


if __name__ == "__main__":
    sys.exit(main())
