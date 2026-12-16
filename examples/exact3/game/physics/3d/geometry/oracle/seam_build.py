"""Resolve imports using the lead's single-unit build and the mesh provider."""
import importlib.util,re
from pathlib import Path

def module(name,path):
    spec=importlib.util.spec_from_file_location(name,path)
    mod=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod

def kernel(code,name):
    body,=re.findall(r"(?m)^fn "+name+r"\([^\n]+\n(?:\t[^\n]*\n|\n)*",code)
    return body

def imported(code,path):
    for line in path.read_text().splitlines(keepends=True):
        if not line.startswith('from "'):
            code+=line
            continue
        file,names=re.fullmatch(r'from "(\w+.lsrk)" import (.+)',line.strip()).groups()
        provider=(Path("shared")/file).read_text()
        for name in names.split(", "):
            assert re.search(r"^pub (fn|record) "+name+r"\b",provider,re.M),name
        if not re.search(r"^pub record "+names.split(",")[0]+r":",code,re.M):
            code+=re.sub(r"(?m)^pub (?=fn [^\n]+Arena\[)","",provider)+"\n"
    return code

def accepted(extra="",src=Path("geometry/seams")):
    mesh=module("mesh_exchange","mesh/oracle/exchange.py")
    code=mesh.joined(extra)
    # Reuse the mesh provider's triangle walk even for the displaced
    # transient layout. Only the incident address operation changes.
    before=kernel(code,"p3_mesh_admits")
    after=before.replace("let list=m.incident.start+m.vertices.count+1",
        "let view=p3_mesh_open(words: s, ordinal: 0, start: 0, length: s.len)").replace(
        "tri: s[list+i]","tri: p3_geo_incident(view:, s:, m:, v:, first: lo, at: i)")
    assert after.count("p3_geo_incident(")==1
    code=code.replace(before,after)
    # The lead's arena specialization already emits clip_plane, vec,
    # store and write. Specialize only the last three callers here.
    for name in ("p3_scan_clip","p3_scan_hits","p3_mesh_pick"):
        body=kernel(code,name)
        for loan in ("poly","buffer","hits"):
            body=body.replace(loan+": Slice[u32]",loan+": Arena[u32]")
        for op in ("clip_plane","convex_store","convex_write","scan_clip","scan_hits"):
            body=body.replace("p3_"+op+"(","p3_arena_"+op+"(")
        body=body.replace("p3_mesh_pick(","p3_geo_arena_pick(")
        body=body.replace("src: poly.take(3*size)","src: poly, words: 3*size")
        body=body.replace("=buffer[k]","=buffer.at(k)").replace("p3_convex_vec(s: poly","p3_arena_convex_vec(s: poly")
        code+="\n"+body
    return imported(code+"\n",src/"accepted.lsrk")
