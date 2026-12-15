"""Use only the archives from this cargo build, including transitive search paths."""
import json
import os
from pathlib import Path
import subprocess
import sys

d = Path(os.environ["TMPDIR"])
libs = json.loads((d / "rlibs.json").read_text())
args = ["rustc", "--edition", "2021", "-O", "-C", "lto=thin", "-C", "panic=abort",
        "-C", "codegen-units=1", "oracle/compare.rs"]
for parent in sorted({Path(p).parent for p in libs.values()}):
    args += ["-L", f"dependency={parent}"]
for local, package in [("exact_layout_shapes", "exact_layout_shapes_libm"),
                       ("platform_shapes", "exact_layout_shapes"),
                       ("exact_layout_unit", "exact_layout_unit"), ("libm", "libm")]:
    args += ["--extern", f"{local}={libs[package]}"]
if sys.argv[1] == "harvest":
    args += ["--cfg", "harvest", "-o", d / "harvest"]
else:
    abi = d / sys.argv[1]
    os.environ["SHAPE_ABI"] = str(abi)
    args += ["-C", f"link-arg={abi / 'shapes.o'}", "-o", abi / "compare"]
subprocess.run(args, check=True)
