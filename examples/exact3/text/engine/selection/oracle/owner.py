"""Compile the same K-only units with instrumented bindings for the oracle."""
import json
import runpy
from pathlib import Path
from run import run,scratch,here
from groups import fragment

folder=Path(__file__).resolve().parent
owners=runpy.run_path(str(folder/"sources.py"))["owners"]

def build():
    compile_owner=runpy.run_path(str(here/"bidi/oracle/build.py"))["build"]
    for name,(kind,file,paths) in owners.items():
        source="\n".join(fragment(here/p) for p in paths)
        (scratch/file).write_text(fragment(folder.parent/file))
        result=compile_owner(run,scratch,source,name,kind,scratch/file)
        (scratch/(name[3:]+"_owner.json")).write_text(json.dumps(result))
