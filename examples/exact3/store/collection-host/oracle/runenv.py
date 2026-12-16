"""Shared offline Cargo inputs and command recording for both check stages."""
import json
import os
import re
import subprocess
import tempfile
from pathlib import Path
from audit import audit

env = os.environ
env["CH_ROOT"] = str(Path.cwd().resolve())
laser = env["LASER"]
root = Path(env["RUST_TREE"]).resolve()
tmp = tempfile.TemporaryDirectory()
d = Path(tmp.name)
commands = []
parity = {}
rust_counts = {}


def run(*args, cwd=None, reject=False):
    cmd = list(map(str, args))
    if cmd[0]==laser and cmd[1] in ("build","verify","test") and not reject:
        audit(Path(cmd[2]).read_text())
    commands.append(" ".join(cmd).replace(laser, "$LASER").replace(str(d), "$WORK")
                    .replace(str(root), "$RUST_TREE").replace(env["CARGO_TARGET_DIR"], "$CARGO_TARGET_DIR"))
    p = subprocess.run(cmd, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if bool(p.returncode) != reject:
        print(commands[-1], p.stdout[-4000:])
        raise RuntimeError(p.returncode)
    if not reject and cmd[0]==laser and cmd[1]=="test":
        passed,total=map(int,re.search(r"(\d+)/(\d+) passed",p.stdout).groups())
        assert total==passed and passed>0
        parity[Path(cmd[2]).stem]=passed
    if not reject and Path(cmd[0]).name in ("native","aq"):
        rust_counts[Path(cmd[0]).name]=int(re.search(r"(\d+) passed",p.stdout)[1])
    return p.stdout


artifacts = run("cargo","test","--release","--locked","--offline","-p","exact-collection-host",
                "--no-run","--message-format=json", cwd=root)
libs = {}
for line in artifacts.splitlines():
    if line.startswith("{"):
        entry = json.loads(line)
        for f in entry.get("filenames", []):
            if f.endswith(".rlib") and entry["profile"]["opt_level"] == "3":
                libs[entry["target"]["name"]] = Path(f)
host = ["--extern", "exact_collection_host="+str(libs["exact_collection_host"])]
env["RUSTUP_TOOLCHAIN"] = run("rustup","show","active-toolchain",cwd=root).split()[0]
rustc = ["rustc","-O","--edition=2021"]
