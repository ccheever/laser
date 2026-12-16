"""Exercise the original debug-only world counters on the same Rust traces."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import original
import returns

assets=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(assets.parent/'oracle'))
from group import source

target=Path(os.environ['CARGO_TARGET_DIR'])
game=Path(os.environ['RUST_TREE']).resolve()/'game'
work=Path(tempfile.mkdtemp(dir=target,prefix='asset-debug.'))
os.environ.update(OUT_DIR=str(work),TMPDIR=str(work))
commands=[]
def run(*args,cwd=work):
    value=subprocess.check_output(args,cwd=cwd,text=True)
    commands.append(' '.join(map(str,args)).replace(str(work),'$work').replace(str(target),'$CARGO_TARGET_DIR').replace(os.environ['LASER'],'$LASER'))
    return value
original.prepare(work,game/'render-core/src')
(work/'unit.lsrk').write_text(source(assets))
run(os.environ['LASER'],'build','unit.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libunit.a')
out=run('cargo','build','--message-format=json','--offline','--locked','--release','-p','exact-game-render-core',cwd=game)
libs={obj['target']['name']:f for l in out.splitlines() if l.startswith('{') for obj in [json.loads(l)]
      for f in obj.get('filenames',[]) if f.endswith(('.rlib','.dylib','.so'))}
flags=['-Ldependency='+d for d in sorted({str(Path(p).parent) for p in libs.values()})]
flags+=['--extern','exact_game_core='+libs['exact_game_core'],'--extern','exact_gpu_device='+libs['exact_gpu_device']]
(work/'debug.rs').write_text('''#![allow(dead_code,unused_imports)]
mod k { include!("abi/unit.rs"); }
include!("world_driver.rs");
use exact_gpu_device::Format;
type LayerWrite=k::RcLayerWrite;
include!("transfer.rs");
include!("overflow.rs");
fn main(){ println!("{} {}",original_world::compare(1_000_000),rollover()); }
''')
run('rustc','--edition=2021','-O','-C','debug-assertions=yes','-C','overflow-checks=no',*flags,
    work/'debug.rs','-Lnative='+str(work),'-lstatic=unit','-o',work/'debug',cwd=game)
n,overflow=run('./debug').split()
count=int(n)
assert overflow=='false'
assert count>=1_000_000
path=assets/'evidence.json'
data=json.loads(path.read_text())
g=data['rungs']['2']['generated']
assert g['worlds']==count and g['overflow_checked']
assert min(g['transfers'],g['names_equal']+g['names_different'])>=1_000_000
data['return_substitutions']=returns.check(work,flags,game,run)
data['world_counters']=dict(inputs=count,commands=commands,overflow_checked=overflow=="true")
path.write_text(json.dumps(data,indent=2)+'\n')
print('World counter comparisons',count,flush=True)
