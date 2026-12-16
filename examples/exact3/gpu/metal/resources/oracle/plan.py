"""Collect descriptor order from the reference loops with logging SDK sinks."""
from pathlib import Path
import os
import shutil
import subprocess
import json
import re

def stage(work):
    work.mkdir(exist_ok=True)
    shutil.copyfile("gm_resource_plan.lsrk",work/"gm_resource_plan.lsrk")
    source=Path("oracle/plan.lsrk").read_text()
    vectors=Path("oracle/plan.vectors").read_text().splitlines()
    for i in range(0,len(vectors),10):
        source+=f"\npub fn test_gm_resources_plan_{i}() -> bool:\n\tfacets fuel\n"
        for expr in vectors[i:i+10]:
            source+="\tif not "+expr+": return false\n"
        source+="\treturn true\n"
    (work/"plan.lsrk").write_text(source)
    return len(vectors)

def harvest(work, record=False):
    root=Path(os.environ["RUST_TREE"])/"gpu/metal"
    r=(root/"src/resources.rs").read_text()
    def part(a,b):
        i=r.index(a)
        return r[i:r.index(b,i)]
    src=Path("oracle/plan.rs").read_text()
    src=src.replace("// STAGES",part("    for (stage, range)", "        // Frame preflight"))
    src=src.replace("/* SLOTS */",part("stage == Stages::Vertex &&", " {"))
    src=src.replace("// COLORS",part("    for (i, t) in d.targets", "        let color"))
    src=src.replace("// DEPTH",part("    if let Some(state) = &d.depth", "        desc.setDepth"))
    src=src.replace("// STATE",part("    let depth = if let Some(state)", "        let ds"))
    arms=part("let object = match cmd","staged.objects.insert").split("\n                Command::")[1:]
    names=["Buffer","Texture","TextureView","Sampler","BakedShaderModule","BindGroupLayout",
           "BindGroup","PipelineLayout","RenderPipeline","ComputePipeline"]
    charges=[]
    for i,name in enumerate(names):
        hits=[a.count("self.count.allocations(1)") for a in arms if a.startswith("Create"+name+"(")]
        charges.append(f'println!("gm_resources_charge({i})=={sum(hits)}");')
    (work/"plan.rs").write_text(src.replace("// CHARGES","\n".join(charges)))
    subprocess.run(["rustc","--edition=2024","-Aunused","-O",work/"plan.rs","-o",work/"observe"],check=True)
    observed=subprocess.check_output([work/"observe"])
    saved=Path("oracle/plan.vectors")
    if record: saved.write_bytes(observed)
    assert saved.read_bytes()==observed

if __name__=="__main__":
    work=Path(os.environ["TMPDIR"])/"plan"
    work.mkdir(exist_ok=True)
    harvest(work,True)
    stage(work)

def verify(work, run, report):
    work=work.parent/"plan"
    total=stage(work)
    harvest(work)
    laser=os.environ["LASER"]
    path=work/"gm_resource_plan.lsrk"
    log=run([laser,"build",path,"--release","--lean","--static-lib",work/"libplan.a"],"plan-build.log")
    good,all_sites=map(int,re.search(r"(\d+)/(\d+) CheckIr",log).groups())
    r1=report["rung1"]
    r1["approved"]+=good
    r1["residual"]+=all_sites-good
    def test(mutation=False):
        t=json.loads(run([laser,"test",work/"plan.lsrk","--json"],"plan.log",expected_failure=mutation))
        from test_report import completed
        completed(t,work/"plan.lsrk",negative=mutation)
        assert set(t["arms"])==set(report["rung2"]["arms"])
        if mutation:
            assert t["failed"]>0
            return t["failed"]
        assert t["ok"] and t["passed"]>0
        return t["passed"]
    n=test()
    wasm=work/"plan.wasm"
    run([laser,"build",work/"plan.lsrk","--target=wasm32","--release","--lean","-o",wasm],"plan-wasm-build.log")
    run(["node","oracle/wasm.mjs",wasm,str(n)],"plan-wasm.log")
    r2=report["rung2"]
    r2["wasm32"]["passed"]+=n
    r2["wasm32"]["bytes"]+=wasm.stat().st_size
    r2["passed"]+=n
    r2["vectors"]["descriptors"]=total
    initial=path.read_text()
    for a,b in [("previous==1 and fragment","previous==1 or fragment"),
                ("cursor[0]<targets","cursor[0]<=targets"),
                ("not vertex or","vertex or"),("kind==3","kind==2"),("slot==count","slot!=count")]:
        assert initial.count(a)==1
        try:
            path.write_text(initial.replace(a,b))
            r2["refused"][a+" -> "+b]=test(True)
        finally:
            path.write_text(initial)
