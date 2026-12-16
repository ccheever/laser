#!/usr/bin/env python3
"""Only redirect the resident and its test harness, preserving Cargo's dependency graph."""
from pathlib import Path
import os
import json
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
if os.environ.get("CARGO_PKG_NAME")=="exact-session" and any(a.endswith("/session/src/lib.rs") for a in args) and "--extern" in args and "inspect_k=" in " ".join(args):
    env={k:v for k,v in os.environ.items() if k.startswith("CARGO_PKG_") or k in ("CARGO_MANIFEST_DIR","CARGO_CRATE_NAME","OUT_DIR","CARGO_MANIFEST_PATH")}
    (work/"compile.json").write_text(json.dumps([os.getcwd(),env,[rustc,*args]]))
os.execvp(rustc,[rustc,*args])
