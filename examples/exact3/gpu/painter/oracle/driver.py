from pathlib import Path
import re, shutil
from exgl import literal

def check(s,r,target,run,test,e,laser):
    src=s/'inspect_driver'
    shutil.copytree(r/'src',src,dirs_exist_ok=True)
    for name in ['pack','document']:
        shutil.copyfile('oracle/adapter/'+name+'.rs',src/(name+'.rs'))
    with (src/'lib.rs').open('a') as f:
        f.write('\nextern crate self as exact_gpu_painter; extern crate self as painter_types; mod document; mod pack; fn main(){gpu::byte_cases();gpu::command_cases();gpu::driver_cases();gpu::merge_cases();gpu::capacity_cases();glyph::shade_cases();}\n')
    with (src/'glyph.rs').open('a') as f:
        f.write('\n'+Path('oracle/driver_glyph.rs').read_text())
    with (src/'gpu.rs').open('a') as f:
        f.write('\n'+Path('oracle/driver.rs').read_text()+Path('oracle/adapter/commands.rs').read_text())
    run("rustc","--edition=2024","-O",src/"lib.rs","--extern",
        "exact_gpu_device="+str(next((target/"release").rglob("libexact_gpu_device*.rlib"))),"-o",s/"inspect_turn")
    data=run(s/"inspect_turn")
    Path("oracle/driver.txt").write_text(data)
    cases=[]
    for i,line in enumerate(data.splitlines()):
        tag,*v=line.split()
        match tag:
            case "upload": expr=f"gp_upload_case(input: {literal(v[0])},expected: {literal(v[1])})"
            case "turn": expr=f"gp_turn_case(trim: {v[0]},progress: {v[1]},expected: {literal(v[2])})"
            case "queue": expr=f"gp_queue_case(n: {v[0]},expected: {literal(v[1])})"
            case "setup": expr=f"gp_setup(live: false,have: 0,need: {v[1]},keys: {v[0]})=={v[2]}"
            case "dim": expr=f"gp_dimension({v[0]})=={v[1]}"
            case "shade": expr=f"gp_sample_case(y: {v[0]},pixels: {literal(v[1])},expected: {literal(v[2])})"
            case "merge": expr=f"gp_merge_case(a: {literal(v[0])},b: {literal(v[1])},expected: {v[2]})"
            case "advance": expr=f"gp_advance(width: {v[0]},leading: 0,taken: {v[1]})=={v[2]}"
            case "room": expr=f"gp_mask_room(count: {v[0]},used: 0,glyphs: 0,atlas: {v[0]},mask: {v[1]})=={v[2]}"
            case "finish": expr=f"gp_finish(encoded: {v[0]},empty: {v[1]},last_busy: {v[2]},flight: {v[3]})=={v[4]}"
            case "command": expr=f"gp_command_case(input: {literal(v[0])},overlay: {v[1]},expected: {v[2]})"
            case "bytes": expr=f"gp_byte_case(start: {v[0]},offset: {v[1]},length: {v[2]},expected: {literal(v[3])})"
            case _: raise ValueError(tag)
        cases.append(f"pub fn test_gp_{tag}_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn {expr}\n")
    src=Path("driver.lsrk").read_text()
    k=s/"driver.lsrk"
    k.write_text(src)
    v=run(laser,"verify",k,"--lean")
    a,n=map(int,re.search(r"(\d+)/(\d+) sites Lean-certified",v).groups())
    run(laser,"build",k,"--lean","--release","--emit-abi",s/"driver_abi","--static-lib",s/"libdriver.a")
    run("rustc","--edition=2021","-O","--crate-type=rlib","--crate-name=gp_driver",s/"driver_abi/driver.rs",
        "-L",s,"-lstatic=driver","-o",s/"libgp_driver.rlib")
    harness=Path("list.lsrk").read_text()+"\n"+Path("oracle/driver_replay.lsrk").read_text()+"\n"+"\n".join(cases)
    test(src+harness,"driver_test")
    seeds=[("dim<16","dim<15"),("if phase==0: return 0","if phase==0: return 1"),
           ("if pop: head","if not pop: head"),("y: base+rows","y: base"),
           ("slot*524288","slot*262144"),("slot*8192","slot*4096"),("missing&2","missing&4"),
           ("scale*alpha","scale"),("prev[6]!=0","prev[6]==0"),("return leading+taken","return leading"),
           ("count>=16","count>=15"),("1048576-reserved","1048575-reserved"),
           ("1+3*format","1+2*format"),("empty and not last_busy","empty and last_busy"),
           ("tag==6 and n==13","tag==6 and n==14"),("dst[3]=record_words[6]","dst[3]=record_words[5]"),
           ("dst[1]=record_words[2]","dst[1]=0"),("frame[start+i]","frame[i]")]
    for j,(old,new) in enumerate(seeds):
        assert old in src
        test(src.replace(old,new)+harness,f"driver_seed{j}",True)
    run(laser,"build",s/"driver_test.lsrk","--lean","--release","--target=wasm32","-o",s/"driver.wasm")
    run("node","oracle/engine_wasm.js",len(cases),"driver")
    e["driver"]=dict(approved=a,residual=n-a,vectors=len(cases),mutations=len(seeds),wasm=len(cases))
