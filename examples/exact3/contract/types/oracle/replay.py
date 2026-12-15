"""Run a Rust trace through the three-arm and Wasm gates, then build each provider."""
from collections import Counter
from pathlib import Path
import pieces
import csv
import json
import re

def codes(modules):
    return {m:pieces.source(Path("lead",m+".lsrk")) for m in modules}

def test_code(modules,tests):
    return "".join(re.sub(r"(?m)^from .*\n","",code)+"\n" for code in modules.values())+tests

def check(ctx,name,modules,mutation_file,render,expected,extras=(),providers=(),harvester=None):
    stage=ctx.step(name+"_rung2")
    if harvester:
        results=harvester(ctx)
    else:
        ctx.compile_rust(name,"--extern",f"contract_syntax={ctx.target}/libcontract_syntax.rlib",*extras)
        results=ctx.run("./"+name)
    (ctx.work/(name+".tsv")).write_text(results)
    assert Path(f"oracle/{name}.tsv").read_text()==results
    rows=list(csv.reader(results.splitlines(),delimiter="\t"))
    counts=dict(Counter(row[0] for row in rows))
    assert counts==expected,counts
    tests=render(rows,ctx.lit)
    prelude=(ctx.work/"text.lsrk").read_text()+"\n"+Path("shared.lsrk").read_text()+"\n"
    prelude+=test_code({m:(ctx.work/(m+".lsrk")).read_text() for m in providers},"")
    src=codes(modules)
    testfile=ctx.work/(name+"_cases.lsrk")
    testfile.write_text(prelude+test_code(src,tests))
    clean=json.loads(ctx.run(ctx.laser,"test",testfile,"--json"))
    assert clean["ok"] and clean["passed"]==tests.count("pub fn test_ct_")
    assert set(clean["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    stage.update(arms=clean["arms"],tests=clean["passed"],vectors=len(rows),operations=counts,rejected=[])
    print(name,counts,"tests",clean["passed"])
    wrong=ctx.work/(name+"_mutant.lsrk")
    for line in Path(f"oracle/{mutation_file}.tsv").read_text().splitlines():
        m,which,old,new=line.split("\t")
        assert src[m].count(old)==1,(m,old)
        changed={**src,m:src[m].replace(old,new)}
        wrong.write_text(prelude+test_code(changed,tests))
        failure=json.loads(ctx.run(ctx.laser,"test",wrong,"--json",reject=True))
        assert failure["failed"]>0,which
        stage["rejected"].append(which)
        print("rejected",which)
    lean=ctx.step(name+"_rung1")
    for m in modules:
        lean[m]=ctx.verify(m+".lsrk")
        ctx.run(ctx.laser,"build",m+".lsrk","--lean","--release","--emit-abi",ctx.work/"abi",
                "--static-lib",ctx.work/("lib"+m+".a"))
        path=Path("lead",m+".lsrk")
        ctx.report["hashes"][str(path)]=ctx.sha(path)
    path=Path(f"oracle/{name}.tsv")
    ctx.report["hashes"][str(path)]=ctx.sha(path)
    w=ctx.step(name+"_wasm32")
    w.update(ctx.verify(testfile,"--target=wasm32"))
    ctx.run(ctx.laser,"build",testfile,"--lean","--release","--target=wasm32","-o",name+".wasm")
    w["passed"]=int(ctx.run("node",ctx.root/"oracle/wasm.js",name+".wasm"))
    assert w["passed"]==clean["passed"]
    print(name,"Wasm",w["passed"])
