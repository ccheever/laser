#!/usr/bin/env python3
"""Build and run a bounded Metal demonstrator; preserve every launched command."""
import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import platform
import random
import subprocess
import time


def fixtures():
    # @ref LLP 0001.013#3-experiments-and-adoption-order — expected bytes independent of either compiled implementation
    cases = []
    rng = random.Random(130013)
    for w, h, kind in [(0, 0, "empty"), (1, 1, "transparent"), (1, 1, "white"),
                       (3, 5, "pattern"), (17, 3, "random"), (31, 7, "random"),
                       (257, 1, "random"), (4, 4, "opaque")]:
        pixels = []
        for i in range(w*h*4):
            channels = [rng.randrange(256) for _ in range(4)]
            if kind == "transparent":
                channels[3] = 0
            elif kind == "white":
                channels = [255]*4
            elif kind == "pattern":
                channels = [(i*37+c*53) % 256 for c in range(4)]
            elif kind == "opaque":
                channels[3] = 255
            pixels.append(channels)
        expected = []
        for y in range(h):
            for x in range(w):
                four = [pixels[(2*y+dy)*(2*w)+2*x+dx] for dy in range(2) for dx in range(2)]
                mean = [(sum(p[c] for p in four)+2)//4 for c in range(4)]
                color = [min(255, (mean[c]*[282,256,230][c]+[768,1280,1792][c])//256) for c in range(3)]
                rgb = [(color[c]*mean[3]+[17,43,91][c]*(255-mean[3])+127)//255 for c in range(3)]
                expected.append(sum(v << (8*c) for c, v in enumerate(rgb+[255])))
        cases.append({"width": w, "height": h, "kind": kind,
                      "input": [sum(v << (8*c) for c, v in enumerate(p)) for p in pixels],
                      "expected": expected})
    return {"schema": 1, "byte_order": "little-endian RGBA8", "cases": cases}


def save(path, value):
    path.write_text(json.dumps(value, indent=2, sort_keys=True)+"\n")


def run(args):
    root = Path(__file__).resolve().parent
    output = root/"raw"/args.run_id
    output.mkdir(parents=True, exist_ok=False)
    build = root/"build"
    build.mkdir(exist_ok=True)
    save(root/"fixtures.json", fixtures())
    sources = [p for p in root.iterdir() if p.suffix in {".py", ".cpp", ".hpp", ".mm", ".metal"}]
    sources += [root/"PLAN.md", root/"fixtures.json"]
    hashes = {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(sources)}
    metadata = {"schema": 1, "started_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
                "supervisor_pid": os.getpid(), "platform": platform.platform(),
                "python": platform.python_version(), "source_sha256": hashes,
                "rounds": args.rounds, "warmups": 5, "commands": [], "environment": []}
    meta_path = output/"metadata.json"
    for cmd in [["uname", "-smr"], ["sysctl", "hw.model", "hw.memsize", "hw.ncpu", "vm.loadavg"],
                ["xcrun", "clang++", "--version"], ["xcrun", "metal", "--version"],
                ["xcrun", "--show-sdk-version"], ["git", "rev-parse", "HEAD"]]:
        p = subprocess.run(cmd, cwd=root, capture_output=True, text=True)
        metadata["environment"].append({"argv": cmd, "returncode": p.returncode,
                                         "stdout": p.stdout, "stderr": p.stderr})
    save(meta_path, metadata)

    inventory = subprocess.run(["system_profiler", "SPDisplaysDataType", "-json"], capture_output=True, text=True)
    if inventory.returncode == 0:
        metadata["gpu_inventory"] = [{k: row.get(k) for k in ("sppci_model", "sppci_cores")}
                                     for row in json.loads(inventory.stdout).get("SPDisplaysDataType", [])]
        save(meta_path, metadata)

    def command(cmd, log):
        started = time.monotonic()
        with (output/log).open("w") as f:
            child = subprocess.Popen(cmd, cwd=root, stdout=f, stderr=subprocess.STDOUT)
            entry = {"argv": cmd, "pid": child.pid, "log": log}
            metadata["commands"].append(entry)
            save(meta_path, metadata)
            code = child.wait()
        entry.update(returncode=code, wall_seconds=time.monotonic()-started)
        save(meta_path, metadata)
        if code:
            raise RuntimeError(f"Command failed ({code}); see {output/log}")

    compile_hashes = {n: hashes[n] for n in ["cpu.cpp", "cpu.hpp", "main.mm"]}
    stamp = build/"source.json"
    if not args.skip_build:
        command(["xcrun", "clang++", "-std=c++17", "-O3", "-ffp-contract=off", "-fno-fast-math",
                 "-Rpass=loop-vectorize", "-c", "cpu.cpp", "-o", "build/cpu.o"], "cpu-build.log")
        command(["xcrun", "clang++", "-std=c++17", "-O2", "-ffp-contract=off", "-fno-fast-math",
                 "-fobjc-arc", "-fblocks", "main.mm", "build/cpu.o", "-framework", "Foundation",
                 "-framework", "Metal", "-o", "build/gpu-compute"], "metal-host-build.log")
        save(stamp, compile_hashes)
    elif not stamp.exists() or json.loads(stamp.read_text()) != compile_hashes:
        raise RuntimeError("--skip-build requires an executable built from these exact sources")
    metadata["executable_sha256"] = hashlib.sha256((build/"gpu-compute").read_bytes()).hexdigest()
    save(meta_path, metadata)
    command([str(build/"gpu-compute"), str(root/"kernels.metal"), str(root/"fixtures.json"), str(args.rounds)], "observations.jsonl")
    rows = [json.loads(line) for line in (output/"observations.jsonl").read_text().splitlines() if line.startswith("{")]
    if not rows or rows[-1] != {"type": "complete", "passed": True, "rounds": args.rounds}:
        raise RuntimeError("Missing successful completion record")
    current = {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(sources)}
    if current != hashes:
        raise RuntimeError("Sources changed during run")
    metadata["finished_utc"] = datetime.datetime.now(datetime.timezone.utc).isoformat()
    metadata["load_after"] = subprocess.check_output(["sysctl", "vm.loadavg"], text=True).strip()
    metadata["observations_sha256"] = hashlib.sha256((output/"observations.jsonl").read_bytes()).hexdigest()
    metadata["passed"] = True
    save(meta_path, metadata)
    print(json.dumps({"output": str(output), "records": len(rows), "passed": True}))


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--run-id", required=True)
    parser.add_argument("--rounds", type=int, default=30)
    parser.add_argument("--skip-build", action="store_true")
    arguments = parser.parse_args()
    if not arguments.run_id.replace("-", "").isalnum() or not 0 <= arguments.rounds <= 100:
        parser.error("Use an alphanumeric/dash run id and 0–100 rounds")
    run(arguments)
