"""Run each integration test once per subject with a recording facade."""
from pathlib import Path
import json,os,subprocess,sys,hashlib
w=Path(sys.argv[1]).resolve()
game=Path(os.environ['RUST_TREE']).resolve()/'game'
os.environ['CARGO_PKG_NAME']='exact-game-camera'
files=[Path(f) for line in (w/'cargo.jsonl').read_text().splitlines() for f in json.loads(line).get('filenames',[])]
deps=['-Ldependency='+str(p) for p in sorted({f.parent for f in files})]
def library(name):
    return next(f for f in files if f.name.startswith('lib'+name) and f.suffix=='.rlib')
def run(*args,**kwargs):
    if subprocess.run(args,**kwargs).returncode: sys.exit('failed '+str(args[0])+' '+str(args[1]))
def rustc(src,*args):
    run('rustc',src,'--edition=2021',*deps,'-Ldependency='+str(w),*args)
def ext(*names):
    return [arg for name in names for arg in ('--extern',name+'='+str(library(name)))]
common=ext('exact_game_core','exact_game_math')
port=w/'libcamera_port.rlib'
system=sys.platform
lib='libcamera.dylib' if system=='darwin' else 'libcamera.so'
var='DYLD_LIBRARY_PATH' if system=='darwin' else 'LD_LIBRARY_PATH'
os.environ[var]=str(w)
run('clang','-O1','-ffp-contract=off','-fPIC','-shared',w/'abi/camera.c','-o',w/lib)
rustc(w/'overlay/game/camera/src/lib.rs','--crate-type=rlib','--crate-name=camera_port',*common,'-o',port,'-Lnative='+str(w),'-ldylib=camera')
stats={}
for label,subject in [('stock',library('exact_game_camera')),('port',port)]:
    folder=w/label
    folder.mkdir(exist_ok=True)
    trace=folder/'libobserve.rlib'
    rustc('oracle/trace.rs','--crate-name=observe','--crate-type=rlib',*common,'--extern','camera_subject='+str(subject),'-o',trace)
    for path in sorted((game/'camera/tests').glob('*.rs')):
        target=folder/path.stem
        target.mkdir(exist_ok=True)
        os.environ['TRACE']=str(target)
        binary=target/'run'
        rustc(path,'--test',*common,*ext('exact_game_render_core'),'--extern','exact_game_camera='+str(trace),'-Lnative='+str(w),'-Cdebuginfo=0','-Cstrip=debuginfo','-o',binary)
        with (target/'test.log').open('w') as log: run(binary,'--test-threads=1',stdout=log)
        traces={}
        for file in sorted(target.iterdir()):
            if file.name in ('run','test.log'): continue
            data=file.read_bytes()
            traces[file.name]=[len(data),hashlib.sha256(data).hexdigest()]
        if label=='stock': stats[path.stem]=traces
        else:
            assert stats[path.stem].keys()==traces.keys(),path
            for name in traces: assert stats[path.stem][name]==traces[name], (path,name)
        print(label,path.stem,len(traces),flush=True)
(w/'traces.json').write_text(json.dumps(stats,indent=2)+'\n')
