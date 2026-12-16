"""Build a seeded differential against the pin separately from vector replay."""
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile
import rowcheck
import linked

here=Path(__file__).resolve().parent
work=Path(tempfile.mkdtemp(dir=os.environ['CARGO_TARGET_DIR'],prefix='spatial_generated.'))
print('Generated in',work,flush=True)
os.environ.update(OUT_DIR=str(work),TMPDIR=str(work),CARGO_PROFILE_RELEASE_LTO='false')
game=Path(os.environ['RUST_TREE']).resolve()/'game'
src=game/'render-core/src'
for name in ('cell','geometry'):
    (work/f'{name}.rs').write_text((src/'spatial'/f'{name}.rs').read_text()+'\n'+
                                  (here/f'{name}_fields.rs').read_text())
text=(src/'spatial.rs').read_text()
bound=text[text.index('#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct BoundId'):text.index('/// A chunk is usually')]
def store_methods(path):
    code=path.read_text()
    return code[code.index('    pub(crate) fn replace_bound('):code.index('    pub(crate) fn sync_spatial(')]
(work/'catalog.rs').write_bytes((here/'catalog.rs').read_bytes())
(work/'arrivals.rs').write_text(bound+(here/'arrival_reference.rs').read_text()+
    '\nimpl Sink<Table> {\n'+store_methods(src/'spatial/store.rs')+'}\nimpl Sink<Spatial> {\n'+store_methods(here/'store.rs')+'}\n')
routes=(here/'route_reference.rs').read_text()
for key,first,last in [('BOUND','    fn bound(&mut self, owner:', '\n}\n\nimpl Registrar'),
                       ('REASSIGN','    pub fn bound_part(', '    /// Replaces a shared local box'),
                       ('PLANS','    fn filter_plans(', '    fn count_visible(')]:
    at=text.index(first)
    routes=routes.replace('// '+key,text[at:text.index(last,at)])
(work/'routes.rs').write_text(routes)
boxes=text[text.index('/// A chunk is usually'):text.index('#[derive(Default)]\nstruct Pending')]
chunk=next(line for line in (src/'order.rs').read_text().splitlines() if 'const CHUNK:' in line)
(work/'stock.rs').write_text('struct Entry((u64,),u32);\n'+chunk+'\n'+boxes)
raw=subprocess.check_output(['cargo','build','--offline','--locked','--release','--message-format=json',
                             '-p','exact-game-render-core'],cwd=game,text=True)
libs={json.loads(s)['target']['name']:f for s in raw.splitlines() if s.startswith('{')
      for f in json.loads(s).get('filenames',[]) if f.endswith(('.rlib','.so','.dylib'))}
flags=['-Ldependency='+d for d in sorted({str(Path(f).parent) for f in libs.values()})]
flags+=['--extern','exact_game_core='+libs['exact_game_core']]
last=Path('sources.order').read_text().split()[-1]
(work/'unit.lsrk').write_text(linked.supplied(rowcheck.code(last)))
subprocess.run([os.environ['LASER'],'build','unit.lsrk','--release','--lean','--emit-abi','abi',
                '--static-lib','libunit.a'],cwd=work,check=True)
(work/'compare.rs').write_bytes((here/'compare.rs').read_bytes())
if 'bench' in sys.argv:
    body=(here/'catalog.rs').read_text()+'\nimpl Sink<Spatial> {\n'+store_methods(here/'store.rs')+'}\n'
    (work/'typed.rs').write_text(body.replace('k::rc_spatial_publish','publish_rows').replace('k::rc_spatial_subscribers','subscribers'))
    src=(here/'compare.rs').read_text()
    (work/'compare.rs').write_text(src[:src.index('fn main()')]+(here/'arrival_bench.rs').read_text()+'\nfn main(){bench_arrival()}\n')
runs={}
small='small' in sys.argv
for overflow,debug in [('yes','no'),('no','yes')]:
    exe=work/('compare-'+overflow)
    subprocess.run(['rustc','--edition=2021','-O','-C','overflow-checks='+overflow,
                    '-C','debug-assertions='+debug,*flags,work/'compare.rs',
                    '-Lnative='+str(work),'-lstatic=unit','-o',exe],cwd=game,check=True)
    if 'bench' in sys.argv:
        import csv,statistics,random
        subprocess.run([exe],cwd=work,check=True)
        table=list(csv.DictReader((work/'arrivals.csv').open()))
        print((work/'arrivals.csv').read_text(),end='')
        for n in ('1','65','512'):
            rows=[r for r in table if r['updates']==n]
            assert len(rows)==21
            for arm,base in [('k_ns','rust_ns'),('k_ns','typed_ns'),('control_ns','rust_ns')]:
                deltas=[100*(int(r[arm])/int(r[base])-1) for r in rows]
                rng=random.Random(387)
                boots=sorted(statistics.median(rng.choices(deltas,k=len(rows))) for _ in range(10000))
                print(n,arm,base,statistics.median(deltas),boots[250],boots[9750])
        sys.exit(0)
    result=json.loads(subprocess.check_output([exe,'16384' if small else '1000000'],cwd=work,text=True))
    print('Overflow',overflow,'debug assertions',debug,result,flush=True)
    assert min(result.values()) >= (16384 if small else 1000000)
    runs['overflow_'+overflow+'_debug_'+debug]=result
if not small:
    path=Path('evidence.json')
    data=json.loads(path.read_text())
    data['rungs']['2']['generated']=runs
    path.write_text(json.dumps(data,indent=2)+'\n')
