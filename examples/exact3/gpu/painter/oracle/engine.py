from pathlib import Path
import re
from exgl import literal

def source():
    src=Path("vendor/device/schema.lsrk").read_text()+"\n"
    for name in ['painter','destination','glyph','blur']:
        tag='DESTINATION_SUFFIX' if name=='destination' else name.upper()+'_WGSL'
        data=Path(f"wgsl/{name}.wgsl").read_bytes()
        src+=f"const gp_{tag}: Slice[u8]="+literal(data.hex())+"\n"
    for name in ('shaders','resources','encode','gpu'):
        src+=Path(name+".lsrk").read_text()+"\n"
    return src

def cases(s,r,target,run):
    import shutil
    src=s/'inspect'
    shutil.copytree(r/'src',src,dirs_exist_ok=True)
    with (src/'lib.rs').open('a') as f:
        f.write('\nfn main(){gpu::engine_cases();}\n')
    with (src/'gpu.rs').open('a') as f:
        for path in ["oracle/adapter/state.rs","oracle/session.rs"]:
            f.write('\n'+Path(path).read_text())
    run("rustc","--edition=2024","-O",src/"lib.rs","--extern",
        "exact_gpu_device="+str(next((target/"release").rglob("libexact_gpu_device*.rlib"))),"-o",s/"inspect_engine")
    data=run(s/"inspect_engine")
    Path("oracle/engine.txt").write_text(data)
    tests=[]
    for i,line in enumerate(data.splitlines()):
        tag,*v=line.split()
        match tag:
            case 'shader': expr=f'gp_shader_case(which: {v[0]},expected: {literal(v[1])})'
            case 'layout': expr=f'gp_layout_case({literal(v[0])})'
            case 'capacity'|'pipeline': expr=f'gp_{tag}({v[0]})=={v[1]}'
            case 'fits': expr=f'gp_fits(instances: {v[0]},atlas: {v[1]})=={v[2]}'
            case 'offset':
                args=f'slot: {v[0]},tile: {v[1]},vertical: {v[2]}'
                expr=f'gp_blur_group({args})=={v[3]} and gp_blur_offset({args})=={v[4]}'
            case 'instance': expr=f'gp_instance_case(y: {v[0]},expected: {literal(v[1])})'
            case 'session':
                expr=f'gp_session_case(before: {literal(v[0])},event: {v[1]},sub: {v[2]},tag: {v[3]},answer: {v[4]},after: {literal(v[5])},ready: {v[6]},charge: {v[7]})'
            case _: raise ValueError(tag)
        tests.append(f'pub fn test_gp_{tag}_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn {expr}\n')
    assert sum('test_gp_instance' in x for x in tests)==4
    return tests

def check(s,r,target,run,test,e,laser):
    src=source()
    k=s/"engine.lsrk"
    k.write_text(src)
    v=run(laser,"verify",k,"--lean")
    a,n=map(int,re.search(r"(\d+)/(\d+) sites Lean-certified",v).groups())
    run(laser,"build",k,"--lean","--release","--emit-abi",s/"engine_abi","--static-lib",s/"libengine.a")
    run("rustc","--edition=2021","-O","--crate-type=rlib","--crate-name=gp_engine",s/"engine_abi/engine.rs",
        "-L",s,"-lstatic=engine","-o",s/"libgp_engine.rlib")
    rows=cases(s,r,target,run)
    tests=Path("oracle/engine_replay.lsrk").read_text()+"\n"+"\n".join(rows)
    test(src+tests,"engine_test")
    seeds=[("dst[9]=20","dst[9]=16"),("if which==1: n+=","if which==2: n+="),
           ("i==5 or i==13","i==5 or i==14"),("slot*32","slot*31"),
           ("used+16399","used+16398"),("instances>gp_MIB/2-gp_STRIDE","instances>=gp_MIB/2-gp_STRIDE"),
           ("bits>>(8*j)","bits>>(4*j)"),("s[10]=0","s[10]=1"),
           ("s[at]=1","s[at]=0"),("s[12]=s[1]","s[12]=0"),
           ("s[p+1]=fresh","s[p+1]=old"),("embedded or tag==sub","embedded and tag==sub"),
           ("s[15]&(~s[pos+1])","s[15]"),("s[3]=gp_PAINTER_MEMORY_CAP_BYTES","s[3]=0"),
           ("s[0]+stride","s[0]"),("s[13]=1","s[13]=0")]
    for j,(old,new) in enumerate(seeds):
        assert old in src
        test(src.replace(old,new)+tests,f"engine_seed{j}",True)
    run(laser,"build",s/"engine_test.lsrk","--lean","--release","--target=wasm32","-o",s/"engine.wasm")
    run("node","oracle/engine_wasm.js",len(rows))
    e["engine"]=dict(approved=a,residual=n-a,vectors=len(rows),mutations=len(seeds),wasm=len(rows))
