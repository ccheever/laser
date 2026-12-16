#!/usr/bin/env python3
"""Supply the test bridge without adding a Cargo dependency or editing the pin."""
import os
from pathlib import Path
import sys

args = sys.argv[1:]
if "--crate-name" in args:
    s = Path(os.environ["S"])
    args.append(f"-Ldependency={s}")
    if args[args.index("--crate-name")+1] == "exact_gpu_vulkan":
        args += ["--extern", f"worker_bridge={s}/libworker_bridge.rlib"]
os.execvp(args[0], args)
