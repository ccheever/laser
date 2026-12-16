"""Regenerate, check and link the snapshot consumer against the pinned workspace."""
import json, os, platform, shutil, subprocess, sys, time
from pathlib import Path
import fixtures, program, replay, overlay, re, faults, bypass, samples
sys.path.append(str(Path(__file__).resolve().parents[2]/'oracle'))
from test_reports import checked

here=Path.cwd()
target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
src=Path(os.environ['RUST_TREE']).resolve()
work=Path(os.environ['TMPDIR']).resolve()
tree=target/'apple-check/exact'
laser=os.environ['LASER']
mode=sys.argv[1:] or []
if mode==['native']:
    tree=work/'exact'
    os.environ['RUSTFLAGS']='--cfg exact_native --cfg exact_typography --cfg exact_scene_admission'
    os.environ['CARGO_TARGET_DIR']=str(target/'apple-native')
record=dict(compiler=os.environ['K_PIN'],rust_pin=os.environ['EXACT3_PIN'],host=platform.platform(),commands=[])

def run(args,cwd=work,negative=False):
    env=os.environ.copy()
    test=args[:2]==[laser,'test']
    if test:
        args=[*args,'--native-timeout-ms','3600000']
        if sys.platform=='darwin': env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
    key=str(len(record['commands']))
    then=time.monotonic()
    p=subprocess.run(args,cwd=cwd,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (work/(key+'.log')).write_text(p.stdout)
    record['commands'].append(dict(command=' '.join(map(str,args)).replace(laser,'$LASER').replace(str(here.parent),'$APPLE').replace(str(target),'$CARGO_TARGET_DIR'),
                                  seconds=round(time.monotonic()-then,3),exit=p.returncode))
    if bool(p.returncode)!=negative:
        print(p.stdout[-1400:],file=sys.stderr)
        raise RuntimeError(f'{work}/{key}.log')
    if test: return json.dumps(checked(p.stdout,[args[2]],negative))
    return p.stdout

def build():
    record['compiler_identity']=run([laser,'--version']).strip()
    assert 'git='+record['compiler'] in record['compiler_identity'].split()
    record['base']=program.verify_providers()
    program.stage(work)
    (work/'shot.lsrk').write_text(program.source())
    out=json.loads(run([laser,'build','shot.lsrk','--release','--lean','--static-lib','./libshot.a',
                        '--emit-abi','./abi','--symbol-prefix','appleshot_','--json']))
    assert out['ok'] and out['verification_mode']=='lean4'
    record['build']={k:v for k,v in out.items() if k in ('lsri_hash','verification_mode','ir_hash','opt','lean_approved','lean_residual')}
    record['lean']={'approved':out['lean_approved'],'residual':out['lean_total']-out['lean_approved']}
    if 'APPLE_LIBRARIES' in os.environ:
        Path(os.environ['APPLE_LIBRARIES']).write_text(str(work/'libshot.a')+'\n')

def prepare():
    if not (tree/'.ready').exists():
        if tree.exists(): shutil.rmtree(tree)
        shutil.copytree(src,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
        (tree/'.ready').write_text(record['rust_pin'])
    assert (tree/'.ready').read_text()==record['rust_pin']
    restore()
    fixtures.install(tree,here/'oracle')

def restore():
    assert not (src/'apple/build.rs').exists()
    (tree/'apple/build.rs').unlink(missing_ok=True)
    for path in ['src/snapshot.rs','src/observation.rs']:
        if (src/'apple'/path).read_bytes()!=(tree/'apple'/path).read_bytes():
            shutil.copyfile(src/'apple'/path,tree/'apple'/path)
    for name in ['snapshot_cases.inc','projection.inc','shot_vectors.rs']:
        (tree/'apple/examples'/name).unlink(missing_ok=True)

def traces(label):
    run(['cargo','build','--offline','--locked','-p','exact-apple-session','--features','gestures','--example','shot_vectors'],tree)
    result=run([target/'debug/examples/shot_vectors'],tree)
    path=here/'oracle/vectors.txt'
    if label=='stock' and mode==['refresh']: path.write_text(result)
    if result!=path.read_text():
        (work/'actual.txt').write_text(result)
        raise RuntimeError('snapshot trace differs from stock, see actual.txt')
    record['vectors']=len(result.splitlines())

def integration(label):
    tests=run(['cargo','test','--offline','--locked','-p','exact-apple-session',
               '--features','gestures','--lib','snapshot_tests'],tree)
    count=int(re.search(r'test result: ok. (\d+) passed',tests)[1])
    assert count>=7
    original=src/'apple/src/snapshot_tests.rs'
    assert original.read_bytes()==(tree/'apple/src/snapshot_tests.rs').read_bytes()
    record[label]=count
    traces(label)

def exercise():
    path=here/'oracle/vectors.txt'
    text=program.source()+'\n'+replay.tests(path)+'\n'+program.private()
    (work/'exercise.lsrk').write_text(text)
    native=json.loads(run([laser,'test','exercise.lsrk','--json']))
    assert native['ok'] and native['passed']==text.count('pub fn test_apple_')
    assert set(native['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    assert native['fuel_exhausted']==0
    record['native']=native
    run([laser,'build','exercise.lsrk','--target=wasm32','--release','--lean','-o','exercise.wasm'])
    record['wasm']=int(run(['node',here.parent/'oracle/wasm.js','exercise.wasm']))
    assert record['wasm']==native['passed']

def native():
    record['rustflags']=os.environ['RUSTFLAGS']
    measured={}
    prepare()
    try:
        for phase in ['stock','adapted']:
            if phase=='adapted':
                overlay.install(here,tree,work)
            out=run(['cargo','test','--offline','--locked','-p','exact-apple-session',
                     '--features','gestures','--lib','snapshot'],tree)
            passed=sorted(re.findall(r'^test (\S+) \.\.\. ok$',out,re.M))
            record[phase]=passed
            print(phase,len(passed),flush=True)
            assert sum(name.startswith('snapshot_tests::') for name in passed)==8
            assert 'snapshot::only_tied_active_titles_need_reading_order' in passed
            for path in ('snapshot_tests.rs','tests.rs'):
                assert (tree/'apple/src'/path).read_bytes()==(src/'apple/src'/path).read_bytes()
            run(['cargo','build','--offline','--locked','-p','exact-apple-session',
                 '--features','gestures','--example','shot_vectors'],tree)
            binary=Path(os.environ['CARGO_TARGET_DIR'])/'debug/examples/shot_vectors'
            measured[phase]=run([binary],tree)
        assert record['stock']==record['adapted']
        assert measured['stock']==measured['adapted']
        data=[json.loads(line) for line in measured['stock'].splitlines()]
        counts=[row[1:] for row in data if row[0]=='measured']
        assert len(counts)==sum(row[0]=='turn' for row in data)==37
        assert sum(not row[0] for row in counts)==3
        assert [False,[0,0],2,2] in counts and [True,[3,4],4,2] in counts
        for ok,(visits,all_visits),total,live in counts:
            if ok: assert all_visits==total and live<=visits<=total
            else: assert visits==all_visits==0
        record['measured']=counts
    finally:
        restore()
    (here/'native-evidence.json').write_text(json.dumps(record,indent=2)+'\n')

def main():
    if mode[:1]==['mutate']:
        return subprocess.run([sys.executable,'-B','oracle/mutate.py',*mode[1:]],check=True)
    assert mode in ([],['build'],['refresh'],['replay'],['adapter'],['faults'],['native'])
    build()
    if mode==['build']: return
    if mode not in (['replay'],['faults']): record['rustc']=run(['rustc','--version']).strip()
    if mode==['native']: return native()
    if mode==['faults']: return faults.check(work,laser,run,record)
    if mode!=['replay']:
        prepare()
        try:
            integration('stock')
            # A prior lead build can have the same Cargo build-script unit.
            # Restrict invalidation to this package in the lane's scratch target.
            run(['cargo','clean','--offline','--locked','-p','exact-apple-session'],tree)
            overlay.install(here,tree,work)
            bypass.instrument(work)
            integration('adapted')
            bypass.check(target/'debug/examples/shot_vectors',work,(here/'oracle/vectors.txt').read_text(),record)
        finally: restore()
    if mode==['adapter']: return
    exercise()
    faults.check(work,laser,run,record)
    if not mode:
        record['verified_sweeps']=samples.verify_saved()
        (here/'evidence.json').write_text(json.dumps(record,indent=2)+'\n')
    print(record['native']['passed'],'native and Pilot,',record['wasm'],'Wasm',flush=True)

if __name__=='__main__': main()
