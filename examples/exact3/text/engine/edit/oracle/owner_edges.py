"""Retest individual surviving owner expressions, including every ambiguous position."""
from owner_sweep import owner_inputs,root,scratch,digest,compiler_pin
import json
from pathlib import Path
import subprocess
import sys

def changes(tag):
    if tag=="source":
        return [(32,">",">=",0),(32,">",">=",1),(32,">",">=",2),
                (46,"not te_edit_clear(edit rows: dst)","false",0),
                (55," and "," or ",0),(65,"<=","<",0),
                (143,">",">=",0),(143,">",">=",1),(176,">",">=",0),(198,"<=","<",0),(211,"raw[2]!=0","true",0)]
    if tag=="cache":
        lines=(root/"cache_owner.lsrk").read_text().splitlines()
        def locate(expr):
            n,=[n for n,s in enumerate(lines,1) if expr in s]
            return n
        return [(32," or "," and ",0),(32," or "," and ",1),
                (92," or "," and ",0),(92," or "," and ",1),
                (106,"control.revision!=revision","false",0),(186,">",">=",0),
                (locate("if present:"),"present","false",0),
                (locate("if control.phase!=4: return 0xffffffff"),"control.phase!=4","false",0),
                (locate("if i==rows.len:"),"i==rows.len","false",0),
                (locate("while bytes.len>n:"),"bytes.len>n","false",0),
                (locate("if row.valid==0:"),"false","true",0)]
    if tag=="profile":
        return [(56,"false","true",0),(75,"false","true",0),(78,"false","true",0),
                (97,"byte==r.start or byte==r.end","false",0),(102,"<","<=",0)]
    raise ValueError(tag)

def setup(tag):
    if tag in ("cache","source"):
        from owner_fast import inputs_for
        name,command,inputs=inputs_for(tag)
    else:
        name,command,inputs=owner_inputs(tag)
    inputs["probe.rs"]=(root/"oracle/owners"/(tag+"_edges.rs")).read_bytes()
    if tag=="source":
        inputs["probe.rs"]=inputs["probe.rs"].replace(b"fn main() {",b"fn main() { check_wide();")
        inputs["probe.rs"]+=(root/"oracle/owners/source_more.rs").read_bytes()
    if tag=="cache":
        inputs["probe.rs"]=inputs["probe.rs"].replace(b"fn main() {",b"fn main() { check_decimals_and_geometry();")
        inputs["probe.rs"]+=(root/"oracle/owners/cache_more.rs").read_bytes()
        before=b"released: Arena[TeEditIndex]=arena_new(0)"
        assert inputs[name].count(before)==1
        inputs[name]=inputs[name].replace(before,b"released: Arena[TeEditIndex]=arena_new(44)")
    if tag=="profile":
        for key in ["box_ends: Arena[TeEditIndex]","words: Arena[TeSafetyWord]","offsets: Arena[TeEditIndex]"]:
            before=(key+"=arena_new(0)").encode()
            assert inputs[name].count(before)==1
            inputs[name]=inputs[name].replace(before,(key+"=arena_new(1)").encode())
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
