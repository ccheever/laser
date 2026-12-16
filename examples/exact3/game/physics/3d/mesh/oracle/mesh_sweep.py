"""Run kmutate only on the mesh files changed by this lane."""
from pathlib import Path
import csv
import hashlib
import os
import re
import sys
sys.path.insert(0,"oracle")
from check import build, laser, run, wasm_linker
from exchange import joined
from contacts import checks

paths=[Path("mesh/access.lsrk"),*sorted(Path("mesh/exchange").glob("*.lsrk"))]


def directory_suite(path):
    # Exercise private publication failures and the shared visitor state.
    lines=["@export_abi","pub fn p3_mt_audit() -> u32:","\tfacets fuel",
           "\tif not test_p3_mesh_loans(): return 1",
           "\tif not test_p3_mesh_invalid_views(): return 2",
           "\tif not test_p3_mesh_visitors(): return 3",
           "\treturn 0"]
    if path.stem=="directory":
        # Exercise the actual size guard at synthetic native lengths, without
        # allocating a multi-GiB store. p3_shape_append can mask a late refusal.
        guard,=re.findall(r"let size=p3_shapes_item[^\n]*\n\s*if (.+): return missing",path.read_text())
        guard=guard.replace("words.len","total")
        lines[-1:-1]=[
            "\tif not p3_mt_forest(): return 4",
            "\tif p3_mt_short(size: 57, total: 0xffffffff, start: 0xffffffc6): return 5",
            "\tif not p3_mt_short(size: 57, total: 0xffffffff, start: 0xffffffc7): return 6"]
        lines.extend(["fn p3_mt_short(size: u64, total, start: u32) -> bool:", "\treturn "+guard,
                      Path("mesh/oracle/exchange/forest.lsrk").read_text()])
    return "\n".join(lines)+"\n"


def prepare(path):
    if path.stem=="access":
        from check_mesh import wasm, library
        wasm(library(extra=Path("mesh/oracle/features.lsrk").read_text(),groups=("mesh",)),False)
        return
    probe=checks()
    if path.stem=="regions":
        start="var winner=p3_region_begin()\n"
        assert probe.count(start)==1
        extra=Path("mesh/oracle/exchange/unranked.lsrk").read_text()
        probe=probe.replace(start,start+"\t\tif not p3_mt_unranked(a:, b:, scan:, request:): return 312\n")+"\n"+extra
    code=joined(probe)+"\n"+probe+"\n"+directory_suite(path)
    # Drop uncalled routines for this focused check, retaining declarations.
    roots={"p3_mt_audit","test_p3_mesh_visitors"}
    if path.stem!="directory":
        roots.add("p3_probe_geometry")
    else:
        roots.add("p3_mt_header")
    code=code.replace("@export_abi\n","")
    pattern=r"(?m)^(?:pub )?fn (\w+)\(.*\n(?:\t.*\n|\n)*"
    bodies={m[1]:m[0] for m in re.finditer(pattern,code)}
    while added:=set(re.findall(r"\b\w+\b","".join(bodies[f] for f in roots)))&bodies.keys()-roots:
        roots.update(added)
    def keep(m):
        if m[1] not in roots:return ""
        return ("@export_abi\n" if m[1] in ("p3_mt_audit","p3_probe_geometry","p3_mt_header") else "")+m[0]
    code=re.sub(pattern,keep,code)
    (build/"fault.lsrk").write_text(code)
    run(laser,"build","fault.lsrk","--dev","--lean","--target=wasm32","-o","fault.wasm")
    run("node","--input-type=module","-e","""
import {readFileSync} from 'node:fs';
const {instance:{exports:w}}=await WebAssembly.instantiate(readFileSync('fault.wasm'));
const ptr=w.memory.grow(1)*65536;
if(w.laser_p3_mt_audit(ptr)!==0 || new Uint32Array(w.memory.buffer,ptr,1)[0]!==0)process.exit(1);
""")
    if path.stem=="directory":
        run("node",Path("mesh/oracle/headers.mjs").resolve(),Path("mesh/oracle/tables.txt").resolve())
    else:
        rows=Path("geometry/oracle/vectors.txt").read_text().splitlines()
        (build/"sample.txt").write_text("\n".join(r for r in rows if r.split()[0] in ("mesh_contact","sweep","shadow"))+"\n")
        run("node",Path("oracle/group.mjs").resolve(),"fault.wasm","sample.txt","p3_probe_geometry")


def test(path):
    wasm_linker()
    read=Path.read_text
    def amended(p,*a,**kw):
        if p==path:
            p=Path(os.environ["KMUTATE_ROOT"])/p.name
        return read(p,*a,**kw)
    Path.read_text=amended
    try:
        prepare(path)
    finally:
        Path.read_text=read


def review(path):
    with Path("mesh/mutation-survivors.tsv").open() as stream:
        notes=csv.DictReader(stream,delimiter="\t")
        expected=[(r["line"],r["was"],r["became"]) for r in notes if r["file"]==str(path)]
    result=build/(path.stem+".tsv")
    with result.open() as stream:
        rows=list(csv.DictReader(stream,delimiter="\t"))
    assert rows
    changes=[]
    source=path.read_text().splitlines()
    for row in rows:
        assert row["file"]==path.name and row["result"] in ("refused","SURVIVED"),row
        assert source[int(row["line"])-1].strip()==row["source"],row
        if row["result"]=="SURVIVED":
            if path.name=="transfer.lsrk" and row["source"]=="requires view.length>0" and (row["was"],row["became"])==(">",">="):
                from guard import followup
                row["followup"]=followup(path)
                row["initial"]=row["result"]
                row["result"]="refused"
            else:
                changes.append((row["line"],row["was"],row["became"]))
    assert sorted(changes)==sorted(expected),(path,changes,expected)
    return dict(sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
                tried=len(rows),refused=len(rows)-len(changes),equivalent=len(changes),
                results=[{k:r[k] for k in ("line","was","became","result","initial","followup") if k in r} for r in rows])


if __name__=="__main__":
    assert sys.argv[1]=="test"
    test(Path(sys.argv[2]))
