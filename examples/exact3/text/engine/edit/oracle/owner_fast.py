"""Mutate only a changed owner. Link each observer to the binding for its own owner."""
import json
import os
from pathlib import Path
import subprocess
import sys
from owner_sweep import owner_inputs, root, scratch, digest, compiler_pin
from groups import fragment

def inputs_for(tag):
    name,command,inputs=owner_inputs(tag)
    # This prefix is the same unmodified layout schema used by the join.
    layout=root.parent/"vendor/layout/shared.lsrk"
    inputs["prefix"]=(fragment(layout)+"\n").encode()+inputs["prefix"]
    inputs["edge.rs"]=(root/"oracle/owners"/(tag+"_edges.rs")).read_bytes()
    # Both programs run against the same generated owner, including the
    # invalid phase and sentinel checks in the supplementary fixture.
    if tag=="source":
        inputs["probe.rs"]+=b'\nmod more { '+inputs["edge.rs"].replace(b'fn main()',b'pub fn test()')+b'\n}\n'
        inputs["probe.rs"]=inputs["probe.rs"].replace(b'fn main() {',b'fn main() { more::test();',1)
    return name,command,inputs

def receipt(tag):
    name,command,inputs=inputs_for(tag)
    # Host symbol names depend on the complete K unit, including a
    # mutation to a method body. A prelinked observer would fail to link.
    fast=command.replace("--lean --release", "--lean --dev")
    assert fast!=command
    vendor=root.parent/"vendor"
    meta=dict(file=name,pin=compiler_pin(),seed=29,limit=40,command=command,
        fast=fast,sha256={k:digest(v) for k,v in inputs.items()},
        script=digest(Path(__file__).read_bytes()),
        dependencies={str(p.relative_to(root.parent)):digest(p.read_bytes()) for p in
            [root/"oracle/owner_sweep.py"]},
        vendor={str(p.relative_to(vendor)):digest(p.read_bytes()) for p in sorted(vendor.rglob("*")) if p.is_file()})
    return meta,inputs

def sweep(tag):
    meta,inputs=receipt(tag)
    dest=scratch/("fast_"+tag)
    work=dest/"work"
    work.mkdir(parents=True,exist_ok=True)
    for k,v in inputs.items(): (work/k).write_bytes(v)
    result=dest/"results.tsv"
    result.unlink(missing_ok=True)
    env=dict(os.environ)
    proc=subprocess.run(["kmutate",meta["file"],"--root",".","--fast",meta["fast"],"--run",meta["command"],
        "--seed","29","--max","40","--jobs","2","--timeout","90","--out",str(result)],cwd=work,env=env)
    if not result.exists():raise RuntimeError(proc.returncode)
    lines=result.read_text().splitlines()
    assert len(lines)==41 and all("\trefused\t" in r or "\tSURVIVED\t" in r for r in lines[1:])
    out=root/"oracle/sweeps"/(tag+"_owner.tsv")
    out.write_bytes(result.read_bytes())
    meta["results"]=digest(out.read_bytes())
    out.with_suffix(".json").write_text(json.dumps(meta,indent=2)+"\n")

if __name__=="__main__":
    sweep(sys.argv[1])
