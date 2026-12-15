import json, os, platform, re, subprocess, sys
from pathlib import Path
s=Path(os.environ['S']).resolve()
laser=os.environ['LASER']
mode=sys.argv[1] if len(sys.argv)>1 else 'check'
def run(*cmd, cwd=s, fail=False):
    p=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    if bool(p.returncode)!=fail:
        print(p.stdout[-3000:])
        raise RuntimeError(cmd)
    return p.stdout

from mutate import declarations
def join(line):
    path,*names=line.split()
    data=Path(path).read_text()
    if not names: return data
    decls=declarations(data)
    return '\n'.join(decls[k] for k in names)
src='\n'.join(join(line) for line in Path('modules').read_text().splitlines())
(s/'tiles.lsrk').write_text(src)
lean=json.loads(run(laser,'verify','tiles.lsrk','--lean','--json'))
assert lean['ok'] and lean['lean_certify_ok']
run(laser,'build','tiles.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libtiles.a')
if mode=='build': sys.exit()
game=Path(os.environ['RUST_TREE']).resolve()/'game'
cargo=['cargo','build','--offline','--locked','--release','-p','exact-game-tiles','--message-format=json']
args=[]
for line in run(*cargo,cwd=game).splitlines():
    if not line.startswith('{'): continue
    a=json.loads(line)
    if a['reason']=='compiler-artifact': args+=['-L','dependency='+str(Path(a['filenames'][0]).parent)]
    if a['reason']=='compiler-artifact' and a['target']['name'] in ['exact_game_tiles','exact_game_core','exact_game_collide','exact_game_render_core','exact_game_2d','exact_game_asset']:
        lib=Path(a['filenames'][0])
        args+=['-L',str(lib.parent), '--extern',a['target']['name']+'='+str(lib)]
run('rustc','--edition=2021','-O','-C','overflow-checks=yes',Path('oracle/main.rs').resolve(),*args,
    '-L',s,'-lstatic=tiles','-o',s/'oracle',cwd=game)
if mode=='bench':
    print(run('./oracle','bench'),end='')
    sys.exit()
vectors=run(s/'oracle',cwd=game)
Path('oracle/vectors.lsrk').write_text(vectors)
vectors=Path('oracle/replay.lsrk').read_text()+'\n'+vectors
tests=re.findall(r'pub fn (test_\w+)\(',vectors)
suite=src+'\n'+vectors
(s/'suite.lsrk').write_text(suite)
print(run(laser,'test','suite.lsrk')[-300:])
wasm=suite+'\n@export_abi\npub fn gt_run() -> u32:\n'
for i,t in enumerate(tests,1): wasm+=f'\tif not {t}(): return {i}\n'
(s/'wasm.lsrk').write_text(wasm+'\treturn 0\n')
run(laser,'build','wasm.lsrk','--release','--lean','--target=wasm32','-o','suite.wasm')
run('node',Path('oracle/wasm.mjs').resolve())
if mode=='replay': sys.exit()
from mutate import mutate
killed=mutate(src,vectors,laser,s,Path('oracle/mutations.tsv').read_text().splitlines())
evidence=dict(exact3='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',compiler='dc92ac9bdf9c69cb80b57c2959c232341494323a',
    host=platform.platform(),rung1=dict(commands=['laser verify tiles.lsrk --lean --json','laser build tiles.lsrk --release --lean --emit-abi abi --static-lib libtiles.a'],
    functions=lean['total_fns'],approved=lean['lean_approved_sites'],residual=lean['lean_total_sites']-lean['lean_approved_sites']),
    rung2=dict(commands=[' '.join(cargo),'rustc -O oracle/main.rs','./oracle','laser test suite.lsrk','laser test fault.lsrk','laser build wasm.lsrk --release --lean --target=wasm32 -o suite.wasm','node oracle/wasm.mjs'],tests=tests,refused=killed,wasm=len(tests)))
Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
