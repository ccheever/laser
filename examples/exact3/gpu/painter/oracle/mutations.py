"""Rebuild each K family from the current checkout and replay stored vectors."""
import json, os, re, subprocess, sys, tempfile
from pathlib import Path
import mathlib, replay, engine, driver, copies, exgl

def read(*names):
    return (mathlib.source() if "turn" in names else "")+"\n".join(Path(x+".lsrk").read_text() for x in names)+"\n"

def stored(family):
    return Path("oracle/"+family+".txt").read_text()

def ops():
    tests="pub fn test_gp_ops() -> bool:\n\tfacets no_gc\n"
    for line in stored('vectors').splitlines():
        _,i,u,d=line.split()
        tests+=f"\tif gp_unbounded({i})!={u}: return false\n"
        tests+=f"\tif gp_reads_destination({i})!={d}: return false\n"
    return read("lib","destination")+tests+"\treturn true\n"

GEOM="lib destination types turn path builders stroke raster clip blur gpu_blur positions".split()
FAMILIES={
    "path":{0,1,15,23,24,28}, "stroke":{2,20,27}, "raster":{3,18,26,29}, "clip":{4,5,11,12,21},
    "blur":{6,7,19,25}, "gpu_blur":{8,9,10,22}, "builders":{13,14}, "turn":{14},
    "positions":{16,17}, "types":{0,1,2,3,7,9,14,16,17,27,28}
}
ENGINE={
    "journal":"passes","cache":"bank pad","payload":"session","inbox":"session",
    "shaders":"shader layout entry","resources":"pipeline offset passes","encode":"capacity fits instance steps",
    "color":"ink diminish","gpu":"session steps","bindings":"create descriptor destroy","passes":"passes",
    "list":"style diminish list admit route run","atlas":"bank pad",
}
DRIVER={"driver":"work turn dim setup finish queue room upload shade merge advance command bytes",
        "producer":"work pair placed room","uploads":"pending"}

def geometry(modes, selected=None):
    src=read(*GEOM)
    harness=read("oracle/replay")
    pre,tail=harness.split("fn gp_replay(")
    replay_fn,stack=tail.split("fn gp_stack_case(")
    header,cases=replay_fn.split("\tif mode==18:",1)
    cases,check=("\tif mode==18:"+cases).split("\tif remaining[0]!=left:")
    arms=re.split(r"(?m)(?=^\tif mode)",cases)
    # Each entry runs just its own branch of the geometry dispatcher.
    body=src+pre+"fn gp_stack_case("+stack
    rows=selected or [x for x in stored("geometry").splitlines() if int(x.split()[0]) in modes]
    for mode in sorted(modes):
        branch=[b for b in arms if b and (mode in map(int,re.findall(r"mode==(\d+)",b.split(':')[0])) or (mode<2 and b.startswith("\tif mode<2:")))]
        assert len(branch)==1
        body+=f"\nfn gp_replay_{mode}("+header+branch[0]+"\tif remaining[0]!=left:"+check
    tests=list(replay.generate("\n".join(rows)))
    assert len(rows)==len(tests)
    for line,t in zip(rows,tests):
        body+=t.replace("gp_replay(",f"gp_replay_{line.split()[0]}(")
    return body

def suite(name):
    if name in ('lib','destination'):
        return ops()
    if name in FAMILIES:
        return geometry(FAMILIES[name])
    if name=='glyph':
        return read('vendor/base/007/text','glyph','oracle/exgl_replay')+'\n'.join(exgl.generate(stored('exgl')))
    if name in ('copies','refusal'):
        return copies.source()+read('oracle/copy_replay')+'\n'.join(copies.generate(stored('copies')))
    if name in ENGINE:
        tags=ENGINE[name].split()
        base=engine.source()+read('oracle/engine_replay','oracle/atlas_replay','oracle/binding_replay','oracle/pass_replay')
        cases=engine.generate(stored('engine'))
    else:
        tags=DRIVER[name].split()
        base=driver.source()+read('list','oracle/driver_replay')
        cases=driver.generate(stored('driver'))
    return base+'\n'.join(t for t in cases if t.split('test_gp_')[1].split('_')[0] in tags)

def focus(src):
    # Drop unreachable declarations so a test of a leaf does not recompile
    # every painter subsystem. Keep the entire reachable K call graph.
    parts=re.split(r'(?m)(?=^(?:pub )?(?:fn|const|record|sum) )',src.replace('@export_abi',''))
    decl={}
    for part in parts[1:]:
        key=re.match(r'(?:pub )?\w+ (\w+)',part)[1]
        assert key not in decl, key
        decl[key]=part
    names=[k for k in decl if k.startswith('test_')]
    assert names
    used=set()
    todo=set(names)
    while todo:
        key=todo.pop()
        used.add(key)
        todo.update((set(re.findall(r'\b\w+',decl[key])) & decl.keys())-used)
    return '\n'.join(p for k,p in decl.items() if k in used),names

def main(name):
    import boundaries
    body,names=focus(suite(name)+boundaries.extra(name)+(boundaries.extra("audit") if name in ("blur","turn") else ""))
    if not native(body,names,False): sys.exit(1)
    print(name,len(names),'passed')

def native(body,names,quiet=True):
    with tempfile.TemporaryDirectory() as work:
        path=Path(work)/'cases.lsrk'
        path.write_text(body)
        run=subprocess.run([os.environ['LASER'],'build',path,'--dev','--lean','--force-all-checks','--json'],text=True,capture_output=True)
        if run.returncode:
            sys.exit((run.stdout+run.stderr)[:500])
        obj=json.loads(run.stdout)['obj_path']
        c=path.with_suffix('.c')
        c.write_text('#include <stdbool.h>\n#include <stdio.h>\n'+
            ''.join(f'extern unsigned laser_{n}(bool*);\n' for n in names)+
            'int main(void){bool ok;\n'+''.join(f'ok=false;if(laser_{n}(&ok)||!ok){{puts("{n}");return 1;}}\n' for n in names)+'return 0;}\n')
        exe=path.with_suffix('.exe')
        subprocess.run(['cc',c,obj,'-lm','-o',exe],check=True)
        return subprocess.run([exe],timeout=10,capture_output=quiet).returncode==0
if __name__=="__main__":
    main(Path(sys.argv[1]).stem)
