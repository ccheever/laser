"""Rejoin the actual kmutate copy and run both Rust-checked vector sets."""
import os
from pathlib import Path
import subprocess
import sys

w = Path(os.environ["STEPS_WORK"])
files = Path("sources.txt").read_text().split()
s = (w / "prefix.lsrk").read_text() + "".join(Path(f).read_text() for f in files)
Path("source.lsrk").write_text(s)
with open("trial.lsrk", "w") as stream:
    subprocess.run([sys.executable, "oracle/focus.py", "source.lsrk", "--abi"],
                   stdout=stream, check=True)
cmd = [os.environ["LASER"], "build", "trial.lsrk", "--release", "--lean", "--target=wasm32"]
for fn in ("cs_steps_parse", "cs_is_launch", "cs_same_launch"):
    cmd.extend(["--wasm-export", "laser_" + fn])
file = os.environ["STEPS_FILE"]
mode = "baseline" if Path(file).read_bytes() == (w / file).read_bytes() else "changed"
with (w / (file + "." + mode + ".log")).open("wb") as log:
    binary = str(Path("trial.wasm").resolve())
    script = str(Path("oracle/wasm.js").resolve())
    for argv, cwd in [(cmd, "."), (["node", script, binary], w),
                      (["node", script, binary], w / "extra"),
                      (["node", "oracle/limits.js", binary], ".")]:
        result = subprocess.run(argv, cwd=cwd, stdout=log, stderr=log)
        if result.returncode:
            sys.exit(result.returncode)
