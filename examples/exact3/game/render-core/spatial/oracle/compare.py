"""Build a seeded differential against the pin separately from vector replay."""
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile
import rowcheck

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
(work/'unit.lsrk').write_text(rowcheck.code(last))
subprocess.run([os.environ['LASER'],'build','unit.lsrk','--release','--lean','--emit-abi','abi',
                '--static-lib','libunit.a'],cwd=work,check=True)
(work/'compare.rs').write_bytes((here/'compare.rs').read_bytes())
runs={}
small='small' in sys.argv
for overflow,debug in [('yes','no'),('no','yes')]:
    exe=work/('compare-'+overflow)
    subprocess.run(['rustc','--edition=2021','-O','-C','overflow-checks='+overflow,
                    '-C','debug-assertions='+debug,*flags,work/'compare.rs',
                    '-Lnative='+str(work),'-lstatic=unit','-o',exe],cwd=game,check=True)
    result=json.loads(subprocess.check_output([exe,'16384' if small else '1000000'],cwd=work,text=True))
    print('Overflow',overflow,'debug assertions',debug,result,flush=True)
    assert min(result.values()) >= (16384 if small else 1000000)
    runs['overflow_'+overflow+'_debug_'+debug]=result
if not small:
    path=Path('evidence.json')
    data=json.loads(path.read_text())
    data['rungs']['2']['generated']=runs
    path.write_text(json.dumps(data,indent=2)+'\n')
