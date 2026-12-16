"""Compare CLI graph edits and paragraph measurements with the stock workspace created by check.sh."""
from pathlib import Path
import os
import shutil
import subprocess
import tempfile

here = Path(__file__).resolve().parent
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
work = target / "ks-build"
abi = work / "abi"
flags = f"-Ldependency={abi} --extern=laser_style={abi}/liblaser_style.rlib"
with tempfile.TemporaryDirectory(dir=target) as directory:
    dest = Path(directory) / "stock"
    shutil.copytree(work / "stock", dest)
    examples = dest / "kernel/style/examples"
    text = here.parents[1] / "properties_text/oracle"
    shutil.copy(text / "reference.inc", examples / "properties_text_reference.inc")
    shutil.copy(text / "pack.inc", examples / "pt_pack.inc")
    shutil.copy(here.parents[1] / "tree/oracle/reference.inc", examples / "tree_reference.inc")
    env = dict(os.environ, RUSTFLAGS=flags, CARGO_TARGET_DIR=str(Path(directory) / "target"))
    env.pop("KS_SKIP_K", None)
    env.pop("KS_TRACE_PATH", None)
    for example in ("batches", "offers"):
        shutil.copy(here / (example + ".rs"), examples)
        subprocess.run(["cargo", "run", "--offline", "--locked", "--release", "-p",
                        "exact-kernel-style", "--example", example], cwd=dest, env=env, check=True)
