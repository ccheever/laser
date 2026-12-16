"""Build separate native sessions from the lead's declarations in import order."""
from pathlib import Path
import json
import re
import sys
import os
folder=Path(__file__).resolve().parent
engine=Path(os.environ.get("ITEMIZE_ENGINE",folder.parents[1]))
sys.path.insert(0,str(engine/"oracle"))
from run import run,scratch,laser
from groups import fragment

sessions={"paragraph":("TeItemizeParagraph",["flow","columns","levels","item_rows","mapped_sources","runs","checkpoints","shape_wait"])}

if "shape_store.lsrk" in (folder.parent/"native.txt").read_text().split():
    sessions["shape_store"]=("TeItemizeShapeStore",["safety","shape_wait"])

def source(name):
    kind,shared=sessions[name]
    paths=[engine/"shared.lsrk",*(engine/"shared"/(module+".lsrk") for module in shared)]
    unit=folder.parent/(name+".lsrk")
    source="\n".join(fragment(p) for p in paths).replace("pub fn ","fn ")
    for imported in re.findall(r'^from "[^"]+" import (.*)$',unit.read_text(),re.M):
        for symbol in imported.split(", "):
            assert re.search(r"^(?:pub )?(?:record|fn) "+symbol+r"\b",source,re.M),symbol
    return source+"\n"+fragment(unit)

def build(name):
    unit="itemize_"+name
    (scratch/(unit+".lsrk")).write_text(source(name))
    data=json.loads(run(laser,"build",unit+".lsrk","--owner",sessions[name][0],"--release","--lean",
        "--emit-abi",unit,"--static-lib","lib"+unit+".a","--json"))
    assert data["verification_mode"]=="lean4"
    a=data["lean_ir"]["approved"]
    return dict(approved=a,residual=data["lean_ir"]["total"]-a)

def stage(src):
    package=src.parents[2]/"itemize_owner"
    for name in sessions:
        build(name)
        unit="itemize_"+name
        (package/(name+".rs")).write_bytes((scratch/unit/(unit+".rs")).read_bytes())
        with (package/"lib.rs").open("a") as out:
            out.write(f'\npub mod {name};\n#[link(name="{unit}",kind="static")] extern "C" {{}}\n')

if __name__=="__main__":
    for name in sessions: print(name,build(name))
