#!/usr/bin/env python3
"""Export pinned incumbent source and build it without changing the consumer."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time

REVISION = "814f12e7250af76f86d828c44b5c208cdd4ba292"
ROOT = Path(__file__).resolve().parent


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--exact", type=Path, default=Path("/Users/ccheever/projects/exact2"))
    parser.add_argument("--reuse-rust", action="store_true")
    args = parser.parse_args()
    build = ROOT / "build"
    build.mkdir(exist_ok=True)
    manifest_path = build / "consumer.json"
    if not args.reuse_rust:
        paths = ["svg-filter/src", "host/svg-raster/src",
                 "host/apple/Sources/ExactKit/SvgFilterMetal.swift",
                 "host/apple/Sources/ExactKit/SvgFilterGPU.swift",
                 "host/apple/Sources/ExactKit/SvgFilterLive.swift",
                 "host/apple/tests/ExactKitTests/SvgFilterMetalTests.swift",
                 "host/apple/metal/SvgFilter.metal"]
        files = subprocess.check_output(["git", "-C", str(args.exact), "ls-tree", "-r", "--name-only",
                                         REVISION, "--", *paths], text=True).splitlines()
        for name in files:
            target = build / "consumer" / name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(subprocess.check_output(["git", "-C", str(args.exact), "show", f"{REVISION}:{name}"]))
        manifest = {"revision": REVISION, "source_sha256": {n: digest(build / "consumer" / n) for n in files},
                    "commands": [], "preparer_pid": os.getpid()}
    else:
        manifest = json.loads(manifest_path.read_text())
        if digest(build / "libexact_svg_raster.a") != manifest["rust_library_sha256"]:
            raise RuntimeError("Rust library does not match its recorded build")
        manifest["remote_commands"] = []
    for name, expected in manifest["source_sha256"].items():
        if digest(build / "consumer" / name) != expected:
            raise RuntimeError(f"Changed consumer source: {name}")

    def command(argv, log):
        start = time.monotonic()
        with (build / log).open("w") as out:
            child = subprocess.Popen(argv, cwd=ROOT, stdout=out, stderr=subprocess.STDOUT)
            entry = {"argv": argv, "pid": child.pid, "log": log}
            manifest["remote_commands" if args.reuse_rust else "commands"].append(entry)
            manifest_path.write_text(json.dumps(manifest, indent=2) + "\n")
            code = child.wait()
        entry.update(returncode=code, seconds=time.monotonic() - start)
        manifest_path.write_text(json.dumps(manifest, indent=2) + "\n")
        if code:
            raise RuntimeError(f"Build failed; see {build / log}")

    if not args.reuse_rust:
        manifest["rustc_version"] = subprocess.check_output(["rustc", "--version", "--verbose"], text=True)
        command(["rustc", "--edition=2021", "--crate-name", "exact_svg_filter", "--crate-type", "rlib", "-O",
                 "-C", "target-cpu=apple-m1", "build/consumer/svg-filter/src/lib.rs", "-o", "build/libexact_svg_filter.rlib"], "rust-filter.log")
        command(["rustc", "--edition=2021", "--crate-name", "exact_svg_raster", "--crate-type", "staticlib", "-O",
                 "-C", "target-cpu=apple-m1", "--extern", "exact_svg_filter=build/libexact_svg_filter.rlib",
                 "build/consumer/host/svg-raster/src/lib.rs", "-o", "build/libexact_svg_raster.a"], "rust-raster.log")
        manifest["rust_library_sha256"] = digest(build / "libexact_svg_raster.a")
    command(["xcrun", "-sdk", "macosx", "metal", "-c", "build/consumer/host/apple/metal/SvgFilter.metal",
             "-o", "build/filter.air"], "metal.log")
    command(["xcrun", "-sdk", "macosx", "metallib", "build/filter.air", "-o", "build/ExactSvgFilter.metallib"], "metallib.log")
    command(["xcrun", "swiftc", "-O", "-swift-version", "5", "-import-objc-header", "bridge.h",
             "build/consumer/host/apple/Sources/ExactKit/SvgFilterGPU.swift",
             "build/consumer/host/apple/Sources/ExactKit/SvgFilterMetal.swift", "harness.swift",
             "-L", "build", "-lexact_svg_raster", "-framework", "Metal", "-framework", "MetalPerformanceShaders",
             "-framework", "CoreImage", "-framework", "CoreGraphics", "-framework", "IOSurface",
             "-o", "build/consumer-bench"], "swift.log")
    manifest["executable_sha256"] = digest(build / "consumer-bench")
    manifest["metallib_sha256"] = digest(build / "ExactSvgFilter.metallib")
    manifest["harness_sha256"] = {n: digest(ROOT / n) for n in ["harness.swift", "bridge.h", "prepare.py", "PLAN.md"]}
    manifest_path.write_text(json.dumps(manifest, indent=2) + "\n")
    print(json.dumps({"prepared": True, "revision": REVISION, "consumer_files": len(manifest["source_sha256"])}))


if __name__ == "__main__":
    main()
