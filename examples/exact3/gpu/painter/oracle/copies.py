import artifacts
from pathlib import Path
import re, shutil
from exgl import literal

def check(s,r,target,run,test,e,laser):
    src=s/'inspect_copies'
    shutil.copytree(r/'src',src,dirs_exist_ok=True)
    with (src/'lib.rs').open('a') as f:
        f.write('\nfn main(){destination::copy_cases();}\n')
    with (src/'destination.rs').open('a') as f:
        f.write('\n'+Path('oracle/copies.rs').read_text())
    run("rustc","--edition=2024","-O",src/"lib.rs","--extern",
        "exact_gpu_device="+str(artifacts.device()),"-o",s/"inspect_plan")
    data=run(s/"inspect_plan")
    Path("oracle/copies.txt").write_text(data)
    cases=generate(data)
    src=source()
    k=s/"copy_plan.lsrk"
    k.write_text(src)
    v=run(laser,"verify",k,"--lean")
    a,n=map(int,re.search(r"(\d+)/(\d+) sites Lean-certified",v).groups())
    run(laser,"build",k,"--lean","--release","--emit-abi",s/"copy_abi","--static-lib",s/"libcopy_plan.a")
    run("rustc","--edition=2021","-O","--crate-type=rlib","--crate-name=gp_copy",s/"copy_abi/copy_plan.rs",
        "-L",s,"-lstatic=copy_plan","-o",s/"libgp_copy.rlib")
    harness=Path("oracle/copy_replay.lsrk").read_text()
    test(src+harness+"\n".join(cases),"copy_test")
    seeds=[("gp_COPY_LIMIT: u64=4096","gp_COPY_LIMIT: u64=4095",29),("return op+6","return op+5",0),("pieces[end+3]=width","pieces[end+3]=0",1),
           ("i: right,tile:)<gp_square","i: right,tile:)<=gp_square",1),
           ("if scratch:","if false and scratch:",6),("if split and","if false and split and",3),
           ("s[2]>gp_PIXEL_LIMIT","s[2]>gp_PIXEL_LIMIT+1",11),
           ("r[4]+erase[4]","r[4]",0),("if fractional: return 3","if fractional: return 2",0)]
    for j,(old,new,index) in enumerate(seeds):
        assert old in src
        test(src.replace(old,new)+harness+cases[index],f"copy_seed{j}",True)
    run(laser,"build",s/"copy_test.lsrk","--lean","--release","--target=wasm32","-o",s/"copies.wasm")
    run("node","oracle/engine_wasm.js",len(cases),"copies")
    e["copies"]=dict(approved=a,residual=n-a,vectors=len(cases),mutations=len(seeds),wasm=len(cases))

def generate(data):
    cases=[]
    for i,line in enumerate(data.splitlines()):
        op,fractional,shaded,initial,shape,extent,answer=line.split()
        cases.append(f"""pub fn test_gp_copy_{i}() -> bool:
	facets no_gc, fuel
	return gp_copy_fixture(op: {op},fractional: {fractional},shaded: {shaded},initial: {literal(initial)},shape: {literal(shape)},extent: {literal(extent)},answer: {literal(answer)})
""")
    return cases

def source():
    # Use the same fit check in two separately linked libraries.
    src=Path("shaders.lsrk").read_text().splitlines()[0]+"\n"
    src+=Path("resources.lsrk").read_text().splitlines()[0]+"\n"
    src+=Path("encode.lsrk").read_text().split("pub fn gp_span_width")[0].replace("@export_abi","").replace("pub fn","fn")
    src+=Path("copies.lsrk").read_text()+"\n"+Path("refusal.lsrk").read_text()
    src=src.replace("gp_fits","gp_copy_fits").replace("gp_capacity","gp_copy_capacity")
    return src
