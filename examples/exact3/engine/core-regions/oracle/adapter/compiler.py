#!/usr/bin/env python3
"""Keep unsafe generated bindings outside the forbid(unsafe_code) crate."""
import os
import sys

args = sys.argv[1:]
args += ["-Ldependency="+os.path.dirname(os.environ["REGIONS_RLIB"])]
if "--crate-name" in args and args[args.index("--crate-name")+1] in ("exact_core_regions","vectors"):
    args += ["--extern", "regions_k="+os.environ["REGIONS_RLIB"]]
os.execvp(args[0],args)
