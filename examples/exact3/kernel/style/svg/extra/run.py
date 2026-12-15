"""Optional typed value comparison against the stock build from svg/check.sh."""
from pathlib import Path
import os, subprocess, shutil, tempfile

base = Path(__file__).resolve().parent
root = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
abi = root/"ks-build/abi"
flags = f"-Ldependency={abi} --extern=laser_style={abi}/liblaser_style.rlib"
with tempfile.TemporaryDirectory(prefix="svg-typed-",dir=root) as output:
    dest = Path(output)/"stock"
    shutil.copytree(root/"ks-build/stock",dest)
    shutil.copy(base/"svg_typed.rs",dest/"kernel/style/examples")
    shutil.copy(base.parent/"oracle/bridge.inc",dest/"kernel/style/examples/svg_bridge.inc")
    env = dict(os.environ,RUSTFLAGS=flags,CARGO_TARGET_DIR=str(Path(output)/"target"))
    env.pop("KS_SKIP_K",None)
    env["CARGO_PROFILE_RELEASE_LTO"]="false"
    subprocess.run(["cargo","run","--offline","--locked","--release","-p",
                    "exact-kernel-style","--example","svg_typed"],cwd=dest,env=env,check=True)
