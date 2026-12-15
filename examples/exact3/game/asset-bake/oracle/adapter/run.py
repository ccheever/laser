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
tests = {}
subprocess.run([sys.executable, "oracle/adapter/overlay.py"], check=True)
game = Path(os.environ["CARGO_TARGET_DIR"]) / "integration/game"
os.environ['CARGO_TARGET_DIR'] = str(Path(os.environ["CARGO_TARGET_DIR"]) / "bridge-target")
os.environ['CARGO_PROFILE_DEV_DEBUG'] = '0'
for package in ["exact-game-asset-bake", "exact-game-scene-text"]:
    cmd = ["cargo", "test", "--offline", "--locked", "--no-fail-fast", "-p", package]
    p = subprocess.run(cmd, cwd=game, stdout=subprocess.PIPE, text=True)
    (d / (package+".log")).write_text(p.stdout)
    if p.returncode:
        print(p.stdout, file=sys.stderr)
    counts = re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored', p.stdout)
    passed, failed, ignored = (sum(map(int, col)) for col in zip(*counts))
    tests[package] = dict(command=' '.join(cmd), passed=passed, failed=failed,
                          ignored=ignored, exit_code=p.returncode)
    print(tests[package], file=sys.stderr, flush=True)
print(json.dumps(tests))
