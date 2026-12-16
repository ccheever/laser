"""Replay frame lookups and all five public frame helpers."""
import csv
import json
from collections import Counter
from pathlib import Path
import os
import re

def harvest(src, work):
    lib = (src/"lib.rs").read_text()
    cases = (src/"scope_tests.rs").read_text()
    begin=lib.index("#[derive(Debug, Clone, Default)]\npub struct Scope")
    scope=lib[begin:lib.index("/// The inferred types of one component",begin)]
    tests=cases[cases.index("fn names(n:"):cases.index("#[test]\nfn refreshing_only_what_changed")]
    sources={"CT_SCOPE":scope,"CT_SCOPE_TESTS":tests.replace("#[test]\n",""),
             "CT_PINNED_FRAME":f'#[path="{src}/frame.rs"] mod pinned;\n'}
    for k,v in sources.items():
        p=work/(k.lower()+".rs")
        p.write_text(v)
        os.environ[k]=str(p)

def render(rows,lit):
    tests=Path("oracle/frame_cases.lsrk").read_text()
    for i,(op,*xs) in enumerate(rows):
        if i%10==0:
            if i: tests+='\treturn true\n'
            tests+=f'\npub fn test_ct_frame_{i}() -> bool:\n\tfacets no_gc, fuel\n'
        if op=="find":
            f="ct_find_case"
            labels="initial count text query expected"
            for j in [2,3]: xs[j]=lit(bytes.fromhex(xs[j]))
        elif op=="bind":
            f="ct_binding_case"
            labels="op tag idx region kind pos ty kind2 pos2 ty2"
        else:
            assert op=="member"
            f="ct_member_case"
            labels="tag shape name expected"
        assert len(labels.split())==len(xs)
        params=", ".join(k+": "+v for k,v in zip(labels.split(),xs))
        tests+=f'\tif not {f}({params}): return false\n'
    return tests+"\treturn true\n"

def check(ctx):
    src,work,root,laser=ctx.src,ctx.work,ctx.root,ctx.laser
    r=ctx.step("frames_rung2")
    harvest(src,work)
    ctx.compile_rust("frame","--extern",ctx.external("contract_syntax"))
    vectors=ctx.run("./frame")
    rows=list(csv.reader(vectors.splitlines(),delimiter="\t"))
    tests=render(rows,ctx.lit)
    r["operations"]=dict(Counter(row[0] for row in rows))
    assert r["operations"]=={"find":145,"bind":19,"member":12}
    imports='from "frame.lsrk" import ct_frame_push_name\nfrom "frame.lsrk" import ct_frame_prepare\n'
    imports+='from "frame.lsrk" import ct_frame_binding, ct_frame_retype\n'
    code={name:Path(f"lead/{name}.lsrk").read_text() for name in ["frame","frames"]}
    for k,v in code.items(): (work/(k+".lsrk")).write_text(v)
    path=work/"bindings_test.lsrk"
    path.write_text(imports+code["frames"]+"\n"+tests)
    v=json.loads(ctx.run(laser,"test",path,"--json"))
    assert v["ok"] and v["passed"]==tests.count("pub fn test_ct_")
    assert set(v["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    r.update(arms=v["arms"],tests=v["passed"],vectors=len(rows),rejected=[])
    print("Frame vectors",len(rows),"tests",v["passed"],r["operations"])
    for line in Path("oracle/frame_mutations.tsv").read_text().splitlines():
        module,name,old,new=line.split("\t")
        assert code[module].count(old)==1, old
        # Mutate the provider on disk as well as checking dependent rebuilds.
        if module=="frame":
            dest=work/"frame.lsrk"
            clean=code[module]
        else:
            dest=path
            clean=imports+code[module]+"\n"+tests
        dest.write_text(clean.replace(old,new))
        try:
            fail=json.loads(ctx.run(laser,"test",path,"--json",reject=True))
            assert fail["failed"]>0
        finally:
            dest.write_text(clean)
        r["rejected"].append(name)
        print("rejected",name)
    l=ctx.step("frames_rung1")
    for module in code:
        l[module]=ctx.verify(module+".lsrk")
    log=ctx.run(laser,"build","frames.lsrk","--lean","--release","--emit-abi",work/"abi",
                "--static-lib",work/"libframes.a")
    a,total=map(int,re.search(r"LEAN (\d+)/(\d+)",log).groups())
    l["native_graph"]=dict(approved=a,residual=total-a)
    w=ctx.step("frames_wasm32")
    joined=(work/"text.lsrk").read_text()+Path("shared.lsrk").read_text()
    joined+=(work/"type_rows.lsrk").read_text()+"\n"
    joined+="".join(re.sub(r"(?m)^from .*\n","",x) for x in code.values())+"\n"+tests
    (work/"fw.lsrk").write_text(joined)
    w.update(ctx.verify("fw.lsrk","--target=wasm32"))
    ctx.run(laser,"build","fw.lsrk","--lean","--release","--target=wasm32","-o","frames.wasm")
    w["passed"]=int(ctx.run("node",root/"oracle/wasm.js","frames.wasm"))
    assert w["passed"]==v["passed"]
    print("Frame native",l["native_graph"],"Wasm",w["passed"])
    assert Path("oracle/frame.tsv").read_text()==vectors
