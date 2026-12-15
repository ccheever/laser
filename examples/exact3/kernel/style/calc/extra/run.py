"""Optional numerical stress run against the stock build from calc/check.sh."""
from pathlib import Path
import os, subprocess, shutil, tempfile

base = Path(__file__).resolve().parent
root = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
abi = root/"ks-build/abi"
flags = f"-Ldependency={abi} --extern=laser_style={abi}/liblaser_style.rlib"
with tempfile.TemporaryDirectory(prefix="calc-numeric-",dir=root) as output:
    dest = Path(output)/"stock"
    shutil.copytree(root/"ks-build/stock",dest)
    shutil.copy(base/"expressions.rs",dest/"kernel/style/examples")
    env = dict(os.environ,RUSTFLAGS=flags,CARGO_TARGET_DIR=str(Path(output)/"target"))
    env.pop("KS_SKIP_K",None)
    subprocess.run(["cargo","run","--offline","--locked","--release","-p",
                    "exact-kernel-style","--example","expressions"],cwd=dest,env=env,check=True)
