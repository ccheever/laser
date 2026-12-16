#!/usr/bin/env python3
"""Only redirect the resident and its test harness, preserving Cargo's dependency graph."""
from pathlib import Path
import os
import sys

rustc,*args=sys.argv[1:]
work=Path(os.environ["INSPECT_OVERLAY"])
if os.environ.get("CARGO_PKG_NAME")=="exact-session":
    for i,a in enumerate(args):
        p=Path(a)
        if a.endswith(".rs") and p.exists():
            rel=p.resolve().relative_to(Path(os.environ["CARGO_MANIFEST_DIR"]).resolve())
            if rel.parts[0]=="tests" or (rel.parts[0]=="src" and not os.environ.get("INSPECT_STOCK")):
                args[i]=str(work/"session"/rel)
                if rel.parts[0]=="src" and not os.environ.get("SES_INSPECT_CONTROL"):
                    args.extend(["--extern","inspect_k="+str(work/"libinspect_k.rlib")])
args.append("-Ldependency="+str(work))
os.execvp(rustc,[rustc,*args])
