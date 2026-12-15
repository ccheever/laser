import json
import os
from pathlib import Path
import re
import subprocess
import sys

root = Path(os.environ["RUST_TREE"])
d = Path(os.environ["S"])
version = json.loads((root/"package.json").read_text())["packageManager"].split('@')[1]
bun = Path.home() / (".bun-"+version) / "bin"
os.environ["PATH"] = str(bun)+os.pathsep+os.environ["PATH"]
os.environ["CARGO_NET_OFFLINE"]="true"
os.environ["RUST_TEST_THREADS"]="1"
os.environ.pop("AB_ORACLE_SKIP_K",None)
tests = {}
subprocess.run([sys.executable, "oracle/adapter/overlay.py"], check=True)
game = Path(os.environ["CARGO_TARGET_DIR"]) / "integration/game"
os.environ['CARGO_TARGET_DIR'] = str(Path(os.environ["CARGO_TARGET_DIR"]) / "bridge-target")
os.environ['CARGO_PROFILE_DEV_DEBUG'] = '0'
for package in ["exact-game-asset-bake", "exact-game-scene-text"]:
    cmd = ["cargo", "test", "--offline", "--locked", "--no-fail-fast", "-p", package]
    if package=="exact-game-scene-text":
        # Retain debug assertions, overflow checks, original stack and
        # watchdog. The million-include check is sensitive to CPU load.
        cmd.extend(["--config","profile.test.package.exact-game-scene-text.opt-level=3"])
    p = subprocess.run(cmd, cwd=game, stdout=subprocess.PIPE, text=True)
    (d / (package+".log")).write_text(p.stdout)
    if p.returncode:
        print(p.stdout, file=sys.stderr)
    counts = re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored', p.stdout)
    passed, failed, ignored = (sum(map(int, col)) for col in zip(*counts))
    tests[package] = dict(command=' '.join(cmd), passed=passed, failed=failed,
                          ignored=ignored, exit_code=p.returncode)
    print(tests[package], file=sys.stderr, flush=True)
# Require failures from skipped K in selected independent integration
# binaries. No test source is changed and these negative counts are
# separate from the original suite results.
controls={}
for binary in ["wav","names","png","aseprite","model_pictures","gltf"]:
    cmd=["cargo","test","--locked","--offline","-p","exact-game-asset-bake","--test",binary]
    p=subprocess.run(cmd,cwd=game,env=dict(os.environ,AB_ORACLE_SKIP_K="1"),
                     stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (d/("skip-"+binary+".log")).write_text(p.stdout)
    errors=p.stdout.count("Fail(771901)")
    assert p.returncode==101 and errors and "test result: FAILED" in p.stdout,p.stdout[-2000:]
    controls[binary]=dict(command=' '.join(cmd),faults=errors,exit_code=p.returncode)
(d/"controls.json").write_text(json.dumps(controls,indent=2))
print(json.dumps(tests))
