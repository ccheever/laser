"""Retest individual surviving owner expressions, including every ambiguous position."""
from owner_sweep import owner_inputs,root,scratch,digest,compiler_pin
import json
from pathlib import Path
import subprocess
import sys

def changes(tag):
    if tag=="source":
        return [(34,">",">=",0),(34,">",">=",1),(54,">",">=",0),(75,"<=","<",0),(84,"raw[2]!=0","true",0)]
    raise ValueError(tag)

def setup(tag):
    name,command,inputs=owner_inputs(tag)
    inputs["probe.rs"]=(root/"oracle/owners"/(tag+"_edges.rs")).read_bytes()
    stamp=dict(pin=compiler_pin(),command=command,
               inputs={k:digest(v) for k,v in inputs.items()},changes=changes(tag))
    return name,command,inputs,stamp

def run(tag):
    name,command,inputs,stamp=setup(tag)
    directory=scratch/("edges_"+tag)
    directory.mkdir(exist_ok=True)
    for k,data in inputs.items(): (directory/k).write_bytes(data)
    for change in [None]+changes(tag):
        lines=inputs[name].decode().splitlines(keepends=True)
        if change:
            line,old,new,idx=change
            pos=-1
            for _ in range(idx+1): pos=lines[line-1].index(old,pos+1)
            row=lines[line-1]
            lines[line-1]=row[:pos]+new+row[pos+len(old):]
        (directory/name).write_text("".join(lines))
        proc=subprocess.run(command,cwd=directory,shell=True,capture_output=True,text=True,timeout=60)
        print(tag,change,proc.returncode,flush=True)
        assert bool(proc.returncode)==bool(change),proc.stderr[-900:]
        if change: assert "panicked" in proc.stderr,proc.stderr[-900:]
    stamp["refused"]=len(changes(tag))
    (root/"oracle/sweeps"/(tag+"_edges.json")).write_text(json.dumps(stamp,indent=2)+"\n")

if __name__=="__main__":
    for tag in sys.argv[1:]:run(tag)
