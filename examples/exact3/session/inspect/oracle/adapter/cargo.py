#!/usr/bin/env python3
"""Preserve the lane's build options for the optional evaluator's nested Cargo."""
import os
import sys

cargo = os.environ["INSPECT_CARGO"]
args = sys.argv[1:]
if args and args[0] in ("build", "rustc"):
    args += [opt for opt in ("--offline", "--locked") if opt not in args]
os.execv(cargo, [cargo, *args])
