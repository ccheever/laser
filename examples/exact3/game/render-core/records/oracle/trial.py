"""Compile only the selected oracle trials against the original release dependencies."""
import json,os,runpy,subprocess,sys,tempfile
from pathlib import Path
group=Path.cwd()
sys.path.insert(0,str(group.parent/'oracle'))
from linked import source
game=Path(os.environ['RUST_TREE'])/'game'
work=Path(tempfile.mkdtemp(prefix='records-trial.',dir=os.environ['CARGO_TARGET_DIR']))
wrapping='--wrapping' in sys.argv
os.environ.update(OUT_DIR=str(work),TMPDIR=str(work),RECORDS_TRIALS='1000000' if wrapping else '4096',RECORDS_ONLY=sys.argv[1])
runpy.run_path('oracle/original.py')['prepare'](work,game/'render-core/src')
(work/'unit.lsrk').write_text(source(group))
(work/'generated.rs').write_bytes((group/'oracle/generated.rs').read_bytes())
subprocess.run([os.environ['LASER'],'build','unit.lsrk','--lean','--release','--emit-abi','abi','--static-lib','libunit.a'],cwd=work,check=True,stdout=subprocess.DEVNULL)
build=subprocess.check_output(['cargo','build','--offline','--locked','--release','-p','exact-game-render-core','--message-format=json'],cwd=game,text=True)
artifacts=[json.loads(line) for line in build.splitlines() if line.startswith('{')]
libs={item['target']['name']:path for item in artifacts for path in item.get('filenames',[]) if path.endswith('.rlib')}
args=['-Ldependency='+d for d in sorted({str(Path(path).parent) for item in artifacts for path in item.get('filenames',[])})]
for name in ['exact_game_core','exact_gpu_device','exact_game_render_core','exact_game_store','exact_gpu_manifest']:
    args+=['--extern',name+'='+libs[name]]
subprocess.run(['rustc','--edition=2021','-O',*( ['-Coverflow-checks=no','-Cdebug-assertions=yes'] if wrapping else ['-Coverflow-checks=yes']),*args,work/'generated.rs','-Lnative='+str(work),'-lstatic=unit','-o',work/'generated'],cwd=game,check=True)
report=json.loads(subprocess.check_output([work/'generated'],text=True))
print(report)
if wrapping:
    assert report['scissor']>=1_000_000
    path=group/'evidence.json'
    doc=json.loads(path.read_text())
    doc['rungs']['2']['wrapping_with_debug_assertions']=dict(command='python3 oracle/trial.py scissor --wrapping',**report)
    path.write_text(json.dumps(doc,indent=2)+'\n')
