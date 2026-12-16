#!/usr/bin/env python3
"""Keep generated host bindings outside the safe core crate."""
import os
import sys

args = sys.argv[1:]
if "--crate-name" in args and args[args.index("--crate-name")+1] == "exact_core":
    args += ["--extern", "core_k=" + os.environ["CP_HOST_RLIB"]]
compiler = os.environ["CP_REGIONS_COMPILER"]
os.execv(compiler, [compiler, *args])
