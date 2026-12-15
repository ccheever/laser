#!/usr/bin/env python3
"""Give just the staged contract library the generated K bindings."""
import os
import sys
from pathlib import Path

args=sys.argv[1:]
args+=["-L","dependency="+str(Path(os.environ["SESSION_BINDINGS"]).parent)]
if os.environ.get("CARGO_PKG_NAME")=="contract" and any(a.endswith("src/lib.rs") for a in args):
    args+=["--extern","session_bindings="+os.environ["SESSION_BINDINGS"]]
os.execvp(args[0],args)
