"""Recompile just the private test target using Cargo's already built dependencies.

Temporary probe modules cannot affect the external graph. Select metadata
by Cargo's full fingerprint or let Cargo compile on unknown layouts.
"""
from pathlib import Path
import json
import shutil


def deps(target):
    base=target/"debug/build"
    rows=list(base.glob("exact-session/*/fingerprint/test-lib-exact_session.json"))
    # After the linked run the stock graph is still present alongside it.
    rows=[row for row in rows if not any(d[1]=="ses_bindings" for d in json.loads(row.read_text())["deps"])]
    if len(rows)!=1:
        return
    args=[]
    for _,name,_,fingerprint in json.loads(rows[0].read_text())["deps"]:
        if name=="ses_bindings":
            continue
        matches=[]
        for path in base.glob(f"*/*/out/lib{name}-*.rlib"):
            tag=path.parent.parent/"fingerprint"/("lib-"+name)
            if tag.is_file() and tag.read_text()==fingerprint.to_bytes(8,"little").hex():
                matches.append(path)
        if len(matches)!=1:
            return
        args+=["--extern",name+"="+str(matches[0])]
    for path in sorted(base.glob("*/*/out")):
        args+=["-L","dependency="+str(path)]
    return args


def link(tree,dest,run,env):
    target=dest.parent
    args=deps(target)
    if not args:
        return
    root=tree/"session"
    env={**env,"CARGO_MANIFEST_DIR":str(root),"CARGO_PKG_NAME":"exact-session","CARGO":shutil.which("cargo")}
    lib=root/"ses_bindings/lib.rs"
    if lib.exists():
        binding=dest/"libses_bindings.rlib"
        run("rustc","--edition=2021","--crate-type=rlib","--crate-name=ses_bindings",
            lib,"-o",binding,env=env)
        args+=["--extern","ses_bindings="+str(binding),"-L",str(dest),"-lstatic=session"]
    binary=dest/"unit"
    run("rustc","--test","--edition=2021","--crate-name=exact_session","src/lib.rs",
        *args,"-o",binary,cwd=root,env=env)
    return binary
