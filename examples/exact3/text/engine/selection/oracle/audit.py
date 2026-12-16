"""Run the engine harness on a disposable copy and publish only in scratch."""
import argparse
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

group = Path(__file__).resolve().parents[1]
engine = group.parent
parser = argparse.ArgumentParser()
parser.add_argument("mode", nargs="?", default="full",
                    choices=("full", "test", "record", "link", "bench", "build", "release"))
mode = parser.parse_args().mode
base = os.getenv("ENGINE_SCRATCH") or os.getenv("CARGO_TARGET_DIR")
root = Path(base or tempfile.mkdtemp(prefix="engine-")).resolve() / "selection"
if root == group:
    raise SystemExit("Choose a scratch directory outside the selection sources")
root.mkdir(parents=True, exist_ok=True)
print("Selection artifacts", root, flush=True)
env = dict(os.environ, TMPDIR=str(root), CARGO_TARGET_DIR=str(root / "target"),
           CLANG_MODULE_CACHE_PATH=str(root / "clang"), PYTHONDONTWRITEBYTECODE="1",
           RUST_TEST_THREADS="4", CARGO_PROFILE_RELEASE_LTO="false")
if not env.get("LASER_CACHE_DIR"):
    (root / "cache").mkdir(exist_ok=True)
    env["LASER_CACHE_DIR"] = str(root / "cache")
for name in ("LASER_CACHE_DIR", "RUST_TREE"):
    if name in env:
        env[name] = str(Path(env[name]).resolve())
for name in ("LASER", "LASER_LEAN_CHECK"):
    if env.get(name) and shutil.which(env[name]):
        env[name] = str(Path(shutil.which(env[name])).absolute())
version = subprocess.check_output([env["LASER"], "--version"], text=True, env=env).strip()
pin = re.search(r"\bgit=([a-f0-9]{40})\b", version)
if not pin or pin[1] != (env.get("K_PIN") or env["LASER_PIN"]):
    raise SystemExit("Laser executable differs from the environment pin: " + version)
print(version, flush=True)
if mode == "build":
    env.pop("RUST_TREE", None)
    subprocess.run([sys.executable, "-B", group/"oracle/sources.py"], env=env, check=True)
    sys.exit(0)
if "RUST_TREE" not in env:
    raise SystemExit("Set RUST_TREE to run Rust comparisons. Use check.sh build for K only.")

# The parent runner creates an isolated group directory and removes its
# evidence file before starting. It expects a fresh report in that location.
parent_run = "group_checks" in group.parts and not (group/"evidence.json").exists()
snapshots = engine.parents[1]/"base/snapshot"
if not snapshots.is_dir() and not parent_run:
    raise SystemExit("Missing base snapshots in the checkout")
if mode == "full":
    (root/"evidence.json").write_text('{"ok":false}\n')
with tempfile.TemporaryDirectory(dir=root, prefix="run-") as temp:
    dest = Path(temp)/("group_checks" if parent_run else "checkout")/"examples/exact3/text/engine"
    def ignore(path, names):
        return [n for n in names if n=="__pycache__" or (Path(path)/n).resolve()==root]
    shutil.copytree(engine, dest, ignore=ignore)
    work = dest/"selection"
    if snapshots.is_dir():
        target = dest.parents[1]/"base/snapshot"
        target.parent.mkdir(parents=True)
        target.symlink_to(snapshots, target_is_directory=True)
    def run(*args):
        subprocess.run([sys.executable, "-B", *args], cwd=work, env=env, check=True)
    if mode=="full":
        try:
            run("oracle/check.py")
            run("oracle/finish.py")
        finally:
            shutil.copytree(work/"oracle/sweeps", root/"sweeps", dirs_exist_ok=True)
        data = json.loads((work/"evidence.json").read_text())
        assert data["ok"] and data["compiler_pin"]==pin[1]
        data["laser_version"] = version
        output = root/"evidence.json"
        output.write_text(json.dumps(data, indent=2)+"\n")
        if parent_run:
            shutil.copyfile(output, group/"evidence.json")
    elif mode=="release":
        env["TE_SELECTION_RELEASE"] = "1"
        run("../oracle/section.py", "selection", "record")
        run("../oracle/section.py", "selection", "link")
    elif mode=="bench":
        run("oracle/bench.py")
        shutil.copyfile(work/"bench.json", root/"bench.json")
    else:
        run("../oracle/section.py", "selection", mode)
