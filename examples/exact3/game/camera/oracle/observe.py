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
    rpath=['-Clink-arg=-Wl,-rpath,'+str(w)] if sys.platform=='darwin' else []
    run('rustc',src,*rpath,'--edition=2021',*deps,'-Ldependency='+str(w),*args)
def ext(*names):
    return [arg for name in names for arg in ('--extern',name+'='+str(library(name)))]
common=ext('exact_game_core','exact_game_math')
port=w/'libcamera_port.rlib'
system=sys.platform
lib='libcamera.dylib' if system=='darwin' else 'libcamera.so'
var='DYLD_LIBRARY_PATH' if system=='darwin' else 'LD_LIBRARY_PATH'
os.environ[var]=str(w)
link=['-dynamiclib','-Wl,-install_name,@rpath/'+lib] if sys.platform=='darwin' else ['-shared']
run('clang','-O1','-ffp-contract=off','-fPIC',*link,w/'abi/camera.c','-o',w/lib)
rustc(w/'overlay/game/camera/src/lib.rs','--crate-type=rlib','--crate-name=camera_port',*common,'-o',port,'-Lnative='+str(w),'-ldylib=camera')
rustc('oracle/generated.rs','-O',*common,'--extern','stock='+str(library('exact_game_camera')),
      '--extern','adapter='+str(port), '-Lnative='+str(w),'-o',w/'generated')
with (w/'generated.log').open('w') as log:
    run(w/'generated',stdout=log)
# Refusal text: K's formatting against Rust's format! on generated inputs.
rustc('oracle/text.rs','-O',*common,'-Lnative='+str(w),'-ldylib=camera','-o',w/'text')
with (w/'text.log').open('w') as log:
    run(w/'text',stdout=log)
# Seeded scenarios over random rig trees, stock against the adapter.
import shutil
shutil.copy('oracle/fuzz.rs',w)
scenarios=os.environ.get('CAM_FUZZ','20000')
fuzz={}
for label,subject in [('stock',library('exact_game_camera')),('port',port)]:
    exe=w/('fuzz-'+label)
    rustc(w/'fuzz.rs','-O','-Cdebug-assertions=on',*common,'--extern','exact_game_camera='+str(subject),'-Lnative='+str(w),'-o',exe)
    result=subprocess.run([exe],capture_output=True,env=dict(os.environ,CAM_FUZZ=scenarios))
    if result.returncode: sys.exit('failed '+str(exe))
    fuzz[label]=result.stdout
if fuzz['stock']!=fuzz['port']:
    a,b=fuzz['stock'].splitlines(),fuzz['port'].splitlines()
    first=next(i for i,(x,y) in enumerate(zip(a+[b''],b+[b''])) if x!=y)
    scenario=next(x for x in reversed(a[:first+1]) if x.startswith(b'scenario'))
    sys.exit(f'fuzz transcripts differ at line {first+1} in {scenario.decode()}: {a[first][:120]!r} {b[first][:120]!r}')
(w/'fuzz.out').write_bytes(fuzz['stock'])
lines=fuzz['stock'].splitlines()
(w/'fuzz.log').write_text(f"{sum(l.startswith(b'scenario') for l in lines)} {len(lines)} {sum(b' panic ' in l for l in lines)}\n")
print('fuzz scenarios',scenarios,'lines',len(lines),flush=True)
os.environ['VIEWS']=str(w/'views.rs')
for name in ['rect','rigs']:
    adapter=w/(name+'-adapter')
    rustc(w/(name+'.rs'),*common,'--extern','exact_game_camera='+str(port),'-Lnative='+str(w),'-o',adapter)
    with (w/(name+'.actual')).open('wb') as rows, (w/(name+'.actual-errors')).open('wb') as errors:
        run(adapter,stdout=rows,stderr=errors)
    run('cmp',w/(name+'.tsv'),w/(name+'.actual'))
    run('cmp',w/(name+'.errors'),w/(name+'.actual-errors'))
# Delivery refusals are results. Built for typed delivery, stock and the
# adapter replay every vector and must raise equal Refusal values.
typed_cfg=['--cfg','exact_camera_delivery_refusals']
stock_typed=w/'libstock_typed.rlib'
rustc(game/'camera/src/lib.rs','--crate-type=rlib','--crate-name=exact_game_camera',*typed_cfg,*common,'-o',stock_typed)
port_typed=w/'libport_typed.rlib'
rustc(w/'overlay/game/camera/src/lib.rs','--crate-type=rlib','--crate-name=camera_port',*typed_cfg,*common,'-o',port_typed,'-Lnative='+str(w),'-ldylib=camera')
typed_refusals=0
for name in ['rect','rigs']:
    outputs=[]
    for label,subject in [('stock',stock_typed),('port',port_typed)]:
        exe=w/(name+'-typed-'+label)
        rustc(w/(name+'.rs'),*common,'--extern','exact_game_camera='+str(subject),'-Lnative='+str(w),'-o',exe)
        result=subprocess.run([exe],capture_output=True)
        if result.returncode: sys.exit('failed '+str(exe))
        (w/(name+'-typed-'+label+'.errors')).write_bytes(result.stderr)
        outputs.append((result.stdout,result.stderr))
    assert outputs[0]==outputs[1],('typed refusals differ',name)
    assert outputs[0][0]==(w/(name+'.tsv')).read_bytes(),name
    typed_refusals+=outputs[0][1].count(b'Refusal {')
assert typed_refusals>0
(w/'typed-refusals.log').write_text(str(typed_refusals)+'\n')
print('typed refusals',typed_refusals,flush=True)
# The crate's own unit tests against K, linked dynamically so that the
# mutation check can run them on each candidate library.
unit=w/'unit'
rustc(w/'overlay/game/camera/src/lib.rs','--test',*common,'-o',unit,'-Lnative='+str(w),'-ldylib=camera')
with (w/'unit.log').open('w') as log:
    run(unit,'--test-threads=1',stdout=log)
# Limits and leaks are results (R12). Interrupted blends nest one level
# per interruption; stock and adapter must reach the same depths on an
# 8 MiB stack, debug and optimized. Caught refusals must keep no memory,
# in ordinary and typed delivery.
shutil.copy('oracle/depth.rs',w)
depth={}
# The stock crate is built by Cargo's dev profile (opt-level 1), so the
# adapter is built the same way here, and again with -O.
for profile,flags in [('dev',['-Copt-level=1','-Cdebug-assertions=on']),('release',['-O','-Cdebug-assertions=on'])]:
    adapter=w/('libcamera_port_'+profile+'.rlib')
    rustc(w/'overlay/game/camera/src/lib.rs',*flags,'--crate-type=rlib','--crate-name=camera_port',*common,'-o',adapter,'-Lnative='+str(w),'-ldylib=camera')
    for label,subject in [('stock',library('exact_game_camera')),('port',adapter)]:
        exe=w/('depth-'+profile+'-'+label)
        rustc(w/'depth.rs',*flags,*common,'--extern','exact_game_camera='+str(subject),'-Lnative='+str(w),'-o',exe)
        result=subprocess.run([exe],capture_output=True,env=dict(os.environ,CAM_DEPTHS='1024,2048,4096,8192'))
        if result.returncode: sys.exit(f'depth {profile} {label} exited {result.returncode}')
        depth[profile,label]=result.stdout
    assert depth[profile,'stock']==depth[profile,'port'],('nested blends differ',profile)
(w/'depth.log').write_bytes(depth['dev','port'])
leaks=[]
for label,subject in [('stock',library('exact_game_camera')),('port',port),('stock typed',stock_typed),('port typed',port_typed)]:
    exe=w/('alloc-'+label.replace(' ','-'))
    rustc('oracle/alloc.rs','-O',*common,'--extern','exact_game_camera='+str(subject),'-Lnative='+str(w),'-o',exe)
    result=subprocess.run([exe],capture_output=True,text=True)
    if result.returncode: sys.exit('failed '+str(exe))
    growth=list(map(int,result.stdout.split()))
    assert growth==[0,0,0],('caught refusals keep memory',label,growth)
    leaks.append(label)
(w/'alloc.log').write_text(' '.join(x.replace(' ','-') for x in leaks)+'\n')
print('nested blends',depth['dev','port'].decode().split()[::5],'caught refusals keep nothing',len(leaks),flush=True)
# The delivery configuration changes only how the adapter raises a refusal.
delivery=w/'typed'
rustc(w/'overlay/game/camera/src/lib.rs','--test','--cfg','exact_camera_delivery_refusals',*common,'-o',delivery,'-Lnative='+str(w),'-lstatic=camera')
with (w/'typed.log').open('w') as log:
    run(delivery,'refusal::tests::','frame::tests::',stdout=log)
# One assertion in the internal tests computes its expected camera with
# the private Rust blend helper. Compile that assertion's helper separately
# from both subjects. It never provides a shot to the implementation.
src=game/'camera/src'
for name in ['math','refusal']:
    (w/('expected_'+name+'.rs')).write_text((src/(name+'.rs')).read_text().split('\n#[cfg(test)]\nmod tests')[0])
internal=w/'reframing.rs'
internal.write_text(f'''#![allow(dead_code)]
pub use exact_game_camera::*;
#[path="expected_math.rs"] mod math;
#[path="expected_refusal.rs"] mod refusal;
#[path={json.dumps(str(src/'reframing_tests.rs'))}] mod reframing_tests;
''')
stats={}
for label,subject in [('stock',library('exact_game_camera')),('port',port)]:
    folder=w/label
    folder.mkdir(exist_ok=True)
    trace=folder/'libobserve.rlib'
    rustc('oracle/trace.rs','--crate-name=observe','--crate-type=rlib',*common,'--extern','camera_subject='+str(subject),'-o',trace)
    for path in sorted((game/'camera/tests').glob('*.rs'))+[internal]:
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
import bypass
bypass.check(w,game,rustc,common)
