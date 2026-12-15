"""Supplementary function coverage on a completed check's work directory."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

w = Path(sys.argv[1]).resolve()
probe = Path(tempfile.mkdtemp(prefix="coverage.", dir=w))
env = dict(os.environ, TRACE=str(probe), LLVM_PROFILE_FILE=str(probe/"%p.profraw"),
           CARGO_PKG_NAME="exact-game-camera")
if sys.platform == "darwin":
    lib = "libcamera.dylib"
    flags = ["-dynamiclib", "-Wl,-install_name,@rpath/"+lib]
    env["DYLD_LIBRARY_PATH"] = str(probe)
else:
    lib = "libcamera.so"
    flags = ["-shared"]
    env["LD_LIBRARY_PATH"] = str(probe)

def run(*args):
    return subprocess.check_output(args, env=env, text=True)

run("clang", "-O0", "-fprofile-instr-generate", "-ffp-contract=off", "-fPIC",
    *flags, w/"abi/camera.c", "-o", probe/lib)
run("clang", "-I"+str(w/"abi"), "oracle/example.c", "-L"+str(probe),
    "-Wl,-rpath,"+str(probe), "-lcamera", "-o", probe/"example")
assert run(probe/"example") == (w/"stock.digest").read_text()
for binary in sorted((w/"port").glob("*/run")):
    run(binary, "--test-threads=1", "--quiet")

# Relink the original inline tests with the instrumented shared object.
files = [Path(f) for line in (w/"cargo.jsonl").read_text().splitlines()
         for f in json.loads(line).get("filenames", [])]
deps = ["-Ldependency="+str(d) for d in sorted({p.parent for p in files})]
for name in ["exact_game_core", "exact_game_math"]:
    path = next(p for p in files if p.name.startswith("lib"+name) and p.suffix==".rlib")
    deps.extend(["--extern", name+"="+str(path)])
run("rustc", "--edition=2021", "--test", w/"overlay/game/camera/src/lib.rs", *deps,
    "-Lnative="+str(probe), "-Clink-arg=-Wl,-rpath,"+str(probe),
    "-ldylib=camera", "-o", probe/"internal")
run(probe/"internal", "--test-threads=1", "--quiet")

tool = os.environ.get("LLVM_PROFDATA", "llvm-profdata")
run(tool, "merge", *probe.glob("*.profraw"), "-o", probe/"profile")
detail = run(tool, "show", "--all-functions", "--counts", probe/"profile")
hits = dict(re.findall(r"laser_(cam_\w+):\n.*?Function count: (\d+)", detail, re.S))
names = {name for p in Path(".").glob("*.lsrk")
         for name in re.findall(r"^(?:pub )?fn (\w+)\(", p.read_text(), re.M)}
missing = sorted(name for name in names if not int(hits.get(name, 0)))
assert names and not missing, missing
(probe/"counts.json").write_text(json.dumps(hits, indent=2)+"\n")
print(len(names), "first-party K functions reached. Counts in", probe/"counts.json")
