import artifacts
from pathlib import Path
import re
from exgl import literal

def source(out=None):
    src=Path("vendor/device/schema.lsrk").read_text()+"\n"
    for name in ['painter','destination','glyph','blur']:
        tag='DESTINATION_SUFFIX' if name=='destination' else name.upper()+'_WGSL'
        data=Path(f"wgsl/{name}.wgsl").read_bytes()
        src+=f"const gp_{tag}: Slice[u8]="+literal(data.hex())+"\n"
    for name in ('shaders','resources','encode','gpu','atlas','color','list','bindings','passes'):
        src+=Path(name+".lsrk").read_text()+"\n"
    return shared(src, ['inbox','cache','journal'],out)

def shared(src,modules,out):
    # The published ABI compiles the record graph. Isolated replay copies
    # use the same declarations locally for their fixed test arrays.
    fields=Path('payload.lsrk')
    types=set()
    for module in modules:
        for line in Path(module+'.lsrk').read_text().splitlines():
            if line.startswith('from "payload.lsrk" import '):
                types.update(line.split(' import ')[1].split(', '))
            elif not line.startswith('from '):
                src+=line+'\n'
    if out is None:
        return fields.read_text()+'\n'+src
    (out/fields.name).write_bytes(fields.read_bytes())
    return 'from "payload.lsrk" import '+', '.join(sorted(types))+'\n'+src

def cases(s,r,target,run):
    import shutil
    src=s/'inspect'
    shutil.copytree(r/'src',src,dirs_exist_ok=True)
    shutil.copyfile(r/'tests/support/steps.rs',src/'steps.rs')
    for name in ['pack','document']:
        shutil.copyfile("oracle/adapter/"+name+".rs",src/(name+".rs"))
    with (src/'lib.rs').open('a') as f:
        f.write('\nextern crate self as exact_gpu_painter; extern crate self as painter_types; mod document; mod pack; mod steps; use CompositeOp::*;\n')
        f.write((s/'ops.rs').read_text())
        f.write('\nfn main(){gpu::engine_cases();glyph::atlas_cases();gpu::ink_cases();gpu::list_cases();gpu::resource_cases();encode::pass_cases();}\n')
    with (src/'glyph.rs').open('a') as f:
        f.write('\n'+Path('oracle/atlas.rs').read_text())
    with (src/'gpu.rs').open('a') as f:
        for path in ["oracle/state.rs","oracle/session.rs","oracle/lists.rs","oracle/resources.rs"]:
            f.write('\n'+Path(path).read_text())
    # Exercise the unchanged render loop on independently constructed step streams.
    encode=(src/'encode.rs').read_text()
    with (src/'encode.rs').open('a') as f:
        f.write('\n'+Path('oracle/steps.rs').read_text())
        f.write('\n'+Path('oracle/passes.rs').read_text())
        f.write("""fn render_fixture(state:&mut EncodeState<'_>,replay:&Replay,steps:Vec<Step>,blur_tiles:Vec<(BlurTile,Option<u32>)>)->bool {
            let f=&mut *state.frame;
            let r=state.r;
            let instance_base=state.slot*MIB/2;
        """)
        f.write(encode[encode.index("    // Lazily create"):])
    run("rustc","--edition=2024","-O",src/"lib.rs","--extern",
        "exact_gpu_device="+str(artifacts.device()),"-o",s/"inspect_engine")
    data=run(s/"inspect_engine")
    Path("oracle/engine.txt").write_text(data)
    tests=generate(data)
    return tests

def check(s,r,target,run,test,e,laser):
    src=source()
    k=s/"engine.lsrk"
    k.write_text(source(s))
    v=run(laser,"verify",k,"--lean")
    a,n=map(int,re.search(r"(\d+)/(\d+) sites Lean-certified",v).groups())
    run(laser,"build",k,"--lean","--release","--emit-abi",s/"engine_abi","--static-lib",s/"libengine.a")
    run("rustc","--edition=2021","-O","--crate-type=rlib","--crate-name=gp_engine",s/"engine_abi/engine.rs",
        "-L",s,"-lstatic=engine","-o",s/"libgp_engine.rlib")
    rows=cases(s,r,target,run)
    tests=Path("oracle/engine_replay.lsrk").read_text()+"\n"+Path("oracle/atlas_replay.lsrk").read_text()+"\n"+Path("oracle/binding_replay.lsrk").read_text()+"\n"+Path("oracle/pass_replay.lsrk").read_text()+"\n"+"\n".join(rows)
    test(src+tests,"engine_test")
    seeds=[("dst[9]=20","dst[9]=16"),("if which==1: n+=","if which==2: n+="),
           ("i==5 or i==13","i==5 or i==14"),("slot*32","slot*31"),
           ("used+16399","used+16398"),("instances>gp_MIB/2-gp_STRIDE","instances>=gp_MIB/2-gp_STRIDE"),
           ("bits>>(8*j)","bits>>(4*j)"),("s[10]=0","s[10]=1"),
           ("s[at]=1","s[at]=0"),("s[12]=s[1]","s[12]=0"),
           ("s[p+1]=fresh","s[p+1]=old"),("embedded or tag==sub","embedded and tag==sub"),
           ("s[15]&(~s[pos+1])","s[15]"),("s[3]=gp_PAINTER_MEMORY_CAP_BYTES","s[3]=0"),
           ("s[0]+stride","s[0]"),("s[13]=1","s[13]=0"),
           ("if h<=32: return 32","if h<=32: return 31"),
           ("if flight[j]==last","if false and flight[j]==last"),
           ("b[at+4]<b[best+4]","b[at+4]>b[best+4]"),
           ("b[at+2]+width+1","b[at+2]+width+2"),
           ("b[2]=b[2]+1","b[2]=b[2]+2"),
           ("dst[y*pitch+x]=pixels[j]","dst[y*pitch+x]=0"),
           ("pitch+255","pitch+0"),
           ("c=c*a","c=c"),("a=a*opacity","a=a"),
           ("if count==index:", "if count==index+1:"),
           ("list[at]=tag","list[at]=0"),("dst[3]=0x41200000","dst[3]=0"),
           ("if fractional: return 1","if fractional: return 0"),
           ("sigma>=0x7f800000","sigma>0x80000000"),("==255)==full","==255)!=full"),
           ("e/k","e*k"),("if tag==7 and not rasterizer","if tag==6 and not rasterizer"),
           ("id: 0,a: gp_MIB","id: 0,a: gp_MIB+16"),
           ("offset: pair*512+256","offset: pair*512+128"),
           ("a: 32,b: 1152","a: 32,b: 1151"),
           ("for i in 5..<69","for i in 5..<68"),
           ("d[7]=gd_BlendFactor_Constant","d[7]=gd_BlendFactor_One"),
           ("fs_blur_v_masked","fs_blur_v_broken"),
           ("gd_Format_Rgba8Unorm,d: 6","gd_Format_R8Unorm,d: 6"),
           ("if (mask&bit)!=0","if (mask&bit)==0"),("slot*(gp_MIB/2)","slot*(gp_MIB/4)"),
           ("if not same:","if same:"),("group+=3","group+=2"),
           ("op: 7+axis","op: 8+axis"),("not scratch:","scratch:")]
    # Select by vector family. Additional ink inputs must never move
    # another family's tests outside its mutation replay.
    groups=[(16,"shader layout capacity fits pipeline offset instance session"),
            (23,"bank pad"),(25,"ink"),(33,"steps style diminish entry list route run admit"),
            (40,"create destroy descriptor"),(len(seeds),"passes")]
    tags=[line.split()[0] for line in Path("oracle/engine.txt").read_text().splitlines()]
    assert len(tags)==len(rows) and set(tags)==set(" ".join(g for _,g in groups).split())
    for j,(old,new) in enumerate(seeds):
        assert old in src
        family=next(names.split() for upper,names in groups if j<upper)
        part=[case for tag,case in zip(tags,rows) if tag in family]
        suite=tests[:tests.index("pub fn test_gp_")]+"\n".join(part)
        test(src.replace(old,new)+suite,f"engine_seed{j}",True)
    run(laser,"build",s/"engine_test.lsrk","--lean","--release","--target=wasm32","-o",s/"engine.wasm")
    run("node","oracle/engine_wasm.js",len(rows))
    e["engine"]=dict(approved=a,residual=n-a,vectors=len(rows),mutations=len(seeds),wasm=len(rows))

def generate(data):
    tests=[]
    for i,line in enumerate(data.splitlines()):
        tag,*v=line.split()
        if tag=='shader': expr=f'gp_shader_case(which: {v[0]},expected: {literal(v[1])})'
        elif tag=='layout': expr=f'gp_layout_case({literal(v[0])})'
        elif tag in ('capacity','pipeline'): expr=f'gp_{tag}({v[0]})=={v[1]}'
        elif tag=='fits': expr=f'gp_fits(instances: {v[0]},atlas: {v[1]})=={v[2]}'
        elif tag=='offset':
            args=f'slot: {v[0]},tile: {v[1]},vertical: {v[2]}'
            expr=f'gp_blur_group({args})=={v[3]} and gp_blur_offset({args})=={v[4]}'
        elif tag=='instance': expr=f'gp_instance_case(y: {v[0]},expected: {literal(v[1])})'
        elif tag=='ink': expr=f'gp_ink_case(rgba: {v[0]},alpha: {v[1]},floor: {v[2]},expected: {literal(v[3])})'
        elif tag=='steps': expr=f'gp_steps_case(rows: {v[0]},expected: {literal(v[1])})'
        elif tag=='style': expr=f'gp_style_case(alpha: 0,expected: {literal(v[0])})'
        elif tag=='diminish': expr=f'gp_style_case(alpha: {v[0]},expected: {literal(v[1])})'
        elif tag=='entry': expr=f'gp_fragment_case(index: {v[0]},expected: {literal(v[1])})'
        elif tag=='list': expr=f'gp_list_case({literal(v[0])})'
        elif tag=='route': expr=f'gp_route(op: {v[0]},fractional: {v[1]},transparent: {v[2]}==0,floor: true,alpha: {v[2]})=={v[3]}'
        elif tag=='run': expr=f'gp_coverage_run(bytes: {literal(v[0])},start: {v[1]})=={v[2]}'
        elif tag=='admit': expr=f'gp_admit_case(tag: {v[0]},overlay: {v[1]},sigma: {v[2]},expected: {v[3]})'
        elif tag=='create': expr=f'gp_create_case(section: {v[0]},dim: {v[1]},format: {v[2]},expected: {literal(v[3])})'
        elif tag=='destroy': expr=f'gp_destroy_case(mask: {v[0]},flags: {v[1]},expected: {literal(v[2])})'
        elif tag=='descriptor': expr=f'gp_desc_case(index: {v[0]},expected: {literal(v[1])},text: {literal(v[2])})'
        elif tag=='passes': expr=f'gp_pass_case(slot: {v[0]},before: {v[1]},after: {v[2]},steps: {literal(v[3])},expected: {literal(v[4])})'
        elif tag=='bank': expr=f'gp_bank_case({literal(v[0])})'
        elif tag=='pad':
            pixels=literal(bytes(range(1,int(v[1])+1)).hex())
            expr=f'gp_pad_case(rgba: {v[0]},pixels: {pixels},expected: {literal(v[2])})'
        elif tag=="session":
            expr=f'gp_session_case(before: {literal(v[0])},event: {v[1]},sub: {v[2]},tag: {v[3]},answer: {v[4]},after: {literal(v[5])},ready: {v[6]},charge: {v[7]})'
        else: raise ValueError(tag)
        tests.append(f'pub fn test_gp_{tag}_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn {expr}\n')
    assert sum('test_gp_instance' in x for x in tests)==4
    return tests
