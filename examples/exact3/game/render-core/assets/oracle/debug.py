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
import adopt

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
(work/'unit.lsrk').write_text(adopt.source())
run(os.environ['LASER'],'build','unit.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libunit.a')
out=run('cargo','build','--message-format=json','--offline','--locked','--release','-p','exact-game-render-core',cwd=game)
libs={obj['target']['name']:f for l in out.splitlines() if l.startswith('{') for obj in [json.loads(l)]
      for f in obj.get('filenames',[]) if f.endswith(('.rlib','.dylib','.so'))}
flags=['-Ldependency='+d for d in sorted({str(Path(p).parent) for p in libs.values()})]
flags+=['--extern','exact_game_core='+libs['exact_game_core'],'--extern','exact_gpu_device='+libs['exact_gpu_device']]
import prepare
g=prepare.geometry((game/'render-core/src/records/geometry.rs').read_text(),published=True)
(work/'ranges.rs').write_text(g[g.index('pub(crate) struct Reaches'):g.index('/// Which views')])
if sys.argv[1:]==['bench']:
    import random,statistics
    (work/'bench.rs').write_bytes((assets/'oracle/reach_bench.rs').read_bytes())
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,
        work/'bench.rs','-Lnative='+str(work),'-lstatic=unit','-o',work/'bench',cwd=game)
    samples=run('./bench')
    print(samples,end='')
    for keys in (4,4096):
        rows=[list(map(int,l.split(','))) for l in samples.splitlines()[1:] if l.startswith(str(keys)+',')]
        assert len(rows)==21
        for column in (3,5):
            ratios=[100*(r[4]/r[column]-1) for r in rows]
            rng=random.Random(439)
            median=statistics.median
            boot=sorted(median(rng.choices(ratios,k=len(rows))) for _ in range(10000))
            print(keys,column,'paired median percent and bootstrap 95% interval',median(ratios),boot[250],boot[9750])
    sys.exit()
(work/'published.rs').write_bytes((assets/'oracle/published.rs').read_bytes())
run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,
    work/'published.rs','-Lnative='+str(work),'-lstatic=unit','-o',work/'published',cwd=game)
trials,hits,writes=map(int,run('./published').split())
assert trials>=1_000_000 and hits and writes
print('Published comparisons',trials,hits,writes,flush=True)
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
data['published']=dict(inputs=trials,hits=hits,rewrites=writes)
data['return_substitutions']=returns.check(work,flags,game,run)
data['world_counters']=dict(inputs=count,commands=commands,overflow_checked=overflow=="true")
path.write_text(json.dumps(data,indent=2)+'\n')
print('World counter comparisons',count,flush=True)
