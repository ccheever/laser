#!/usr/bin/env python3
"""Build only under the authorized external source/build directory, offline after fetch."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
EXT = ROOT.parent / "_src/a0"
BUILD = EXT / "build"
PIN = "c8c56a20f8f621e6a966b716b31f1dedab6a41e3"
LIB = EXT / ("libdeflate-" + PIN)
REGISTRY = Path.home() / ".cargo/registry/src/index.crates.io-1949cf8c6b5b557f"


def run(args):
    print("+", " ".join(map(str, args)), flush=True)
    subprocess.run(list(map(str, args)), check=True, cwd=ROOT,
                   env={**os.environ, "TMPDIR": str(BUILD)})


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def main():
    BUILD.mkdir(parents=True, exist_ok=True)
    # Upstream unconditionally sets Release to -O2; use its unmodified RelWithDebInfo path.
    run(["cmake", "-S", LIB, "-B", BUILD / "libdeflate", "-DCMAKE_BUILD_TYPE=RelWithDebInfo",
         "-DCMAKE_C_FLAGS_RELWITHDEBINFO=-O3 -g -mcpu=native -DNDEBUG",
         "-DLIBDEFLATE_BUILD_SHARED_LIB=OFF", "-DLIBDEFLATE_BUILD_GZIP=OFF",
         "-DLIBDEFLATE_BUILD_TESTS=OFF"])
    run(["cmake", "--build", BUILD / "libdeflate", "-j", "6"])
    flags = (BUILD / "libdeflate/CMakeFiles/libdeflate_static.dir/flags.make").read_text()
    assert "-O3 -g -mcpu=native -DNDEBUG" in flags and "-O2" not in flags
    common = ["rustc", "-C", "opt-level=3", "-C", "target-cpu=native",
              "-C", "debuginfo=2"]
    run(common + ["--edition=2018", "--crate-type=rlib", "--crate-name=simd_adler32",
                  '--cfg=feature="std"', '--cfg=feature="const-generics"',
                  REGISTRY / "simd-adler32-0.3.10/src/lib.rs",
                  "-o", BUILD / "libsimd_adler32.rlib"])
    run(common + ["--edition=2021", "--crate-type=rlib", "--crate-name=fdeflate",
                  "--extern", "simd_adler32=" + str(BUILD / "libsimd_adler32.rlib"),
                  REGISTRY / "fdeflate-0.3.7/src/lib.rs", "-o", BUILD / "libfdeflate.rlib"])
    run(common + ["--edition=2021", "--crate-type=staticlib", "--crate-name=incumbent", "-C", "panic=abort",
                  "-L", "dependency=" + str(BUILD), "--extern",
                  "fdeflate=" + str(BUILD / "libfdeflate.rlib"), HERE / "fdeflate.rs",
                  "-o", BUILD / "libincumbent.a"])
    run(["cc", "-std=c11", "-O3", "-g", "-mcpu=native", "-Wall", "-Wextra", "-Werror",
         "-I", LIB, "-c", HERE / "inflate.c", "-o", BUILD / "inflate.o"])
    run(["cc", "-g", BUILD / "inflate.o", BUILD / "libdeflate/libdeflate.a",
         BUILD / "libincumbent.a", "-lz", "-lpthread", "-lm", "-o", BUILD / "inflate-bench"])
    run(["dsymutil", BUILD / "inflate-bench", "-o", BUILD / "inflate-bench.dSYM"])
    files = [HERE / n for n in ["inflate.c", "fdeflate.rs", "build.py"]]
    files += [BUILD / "inflate-bench", BUILD / "libdeflate/libdeflate.a"]
    receipt = {"libdeflate_commit": PIN, "files": {str(p.relative_to(ROOT.parent)): sha(p) for p in files}}
    receipt["libdeflate_flags_make"] = flags
    receipt["compilers"] = {c: subprocess.check_output([c, "--version"], text=True) for c in ["cc", "rustc"]}
    receipt["crate_tree_hashes"] = {}
    for name in ["fdeflate-0.3.7", "simd-adler32-0.3.10"]:
        tree = {str(p.relative_to(REGISTRY / name)): sha(p) for p in sorted((REGISTRY / name).rglob("*.rs"))}
        receipt["crate_tree_hashes"][name] = tree
    (HERE / "recorded/build.json").write_text(json.dumps(receipt, indent=2) + "\n")


if __name__ == "__main__":
    main()
