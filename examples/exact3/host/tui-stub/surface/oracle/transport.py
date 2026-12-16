"""Build the wire owner and the Plan diagnostic formatter in scratch."""
import json
import os
from pathlib import Path
import shutil
import subprocess

HERE = Path("surface")
SHARED = ["text", "root_frame", "value_traversal", "property_request", "source_signature"]
FORMAT = [HERE/"vendor/plan/debug.lsrk"] + [
    HERE/"vendor/plan/values"/(name+".lsrk") for name in
    ["num_records", "num_decimal", "num_writer", "num_digits", "num_text", "format"]]


def files(name):
    if name == "transport":
        return [Path("types.lsrk"), *(Path("shared",x+".lsrk") for x in SHARED),
                HERE/"conversion.lsrk"]
    assert name == "messages"
    from sources import PLAN, VALUES
    return [Path("vendor/base/text.lsrk"), *map(Path,PLAN+VALUES), *FORMAT]


def walk():
    src = (HERE/"conversion.lsrk").read_text()
    return src[src.index("fn tui_wire_walk("):]


def stage(tmp,name,tests=False):
    tmp.mkdir(parents=True,exist_ok=True)
    source = (HERE/"storage"/(name+".lsrk")).read_text()
    if name == "messages":
        source = "\n".join(p.read_text() for p in files(name))+"\n"+source
    else:
        source += "\n"+walk()
        modules = files(name)[:-1]
        for src in modules:
            shutil.copyfile(src,tmp/src.name)
        if not tests:
            # Declaration-only imports are supported by native --owner.
            # Join executable siblings unchanged apart from their imports.
            joined = "\n".join([p.read_text() for p in modules[1:]]+[source])
            source = 'from "types.lsrk" import TuiRequest, TuiSignature\n' + "\n".join(
                line for line in joined.splitlines() if not line.startswith("from "))+"\n"
    if tests:
        source += (HERE/"oracle"/(name+".lsrk")).read_text()
    entry = tmp/(name+".lsrk")
    entry.write_text(source)
    return entry


def build(tmp,name):
    entry = stage(tmp/name,name)
    mode = ["--owner","TuiWire"] if name=="transport" else []
    cmd = [os.environ["LASER"],"build",entry,*mode,"--release","--lean","--emit-abi",tmp,
           "--static-lib",tmp/("lib"+name+".a"),"--json"]
    p = subprocess.run(cmd,text=True,capture_output=True)
    if p.returncode:
        raise RuntimeError(p.stdout[-2000:]+p.stderr[-2000:])
    result = json.loads(p.stdout)
    assert result["verification_mode"] == "lean4"
    from runpy import run_path
    run_path("surface/oracle/link.py")["localize"](tmp/("lib"+name+".a"),owner=bool(mode))
    if mode:
        assert result["owner"] == "TuiWire"
        return result["lean_ir"]
    assert result["ok"]
    return dict(approved=result["lean_approved"],total=result["lean_total"])
