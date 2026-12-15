#!/usr/bin/env python3
"""Build the pinned admission rules for pointer events in a separate Cargo unit."""
import os
import sys

args = sys.argv[1:]
if "--crate-name" in args:
    args.extend(["--cfg", "exact_host_appkit"])
if os.environ.get("CP_INNER_WRAPPER"):
    args.insert(0, os.environ["CP_INNER_WRAPPER"])
os.execvp(args[0], args)
