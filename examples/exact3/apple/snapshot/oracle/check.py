"""Regenerate, check and link the snapshot consumer against the pinned workspace."""
import hashlib, json, os, platform, shutil, subprocess, sys, time
from pathlib import Path
import regressions, branches, extra, render, points, sweeps, document, full, fixtures, program, replay, overlay, re, faults, bypass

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
    if args[:2]==[laser,'test'] and sys.platform=='darwin':
        env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
    key=str(len(record['commands']))
    then=time.monotonic()
    p=subprocess.run(args,cwd=cwd,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (work/(key+'.log')).write_text(p.stdout)
    record['commands'].append(dict(command=' '.join(map(str,args)).replace(laser,'$LASER').replace(str(here.parent),'$APPLE').replace(str(target),'$CARGO_TARGET_DIR'),
                                  seconds=round(time.monotonic()-then,3),exit=p.returncode))
    if negative is not None and bool(p.returncode)!=negative:
        print(p.stdout[-1400:],file=sys.stderr)
        raise RuntimeError(f'{work}/{key}.log')
    return p.stdout

def observed_source():
    return 'from "probe.lsrk" import AppleProbe\n'+program.source()+'\n'+Path('render.lsrk').read_text()+'\n'+extra.catalogue(join=False)

def build():
    record['rustc']=run(['rustc','--version']).strip()
    version=run([laser,'--version'])
    record['compiler']=re.search(r'git=([a-f0-9]+)',version)[1]
    assert record['compiler']==os.environ['K_PIN'],version
    record['base']=program.verify_providers()
    print("Base snapshot",record['base'],flush=True)
    record['vendor_sha256']={str(p):hashlib.sha256(p.read_bytes()).hexdigest()
                             for p in sorted(Path('vendor').glob('*/*.lsrk'))}
    program.stage(work)
    shutil.copyfile(here/'probe.lsrk',work/'probe.lsrk')
    (work/'shot.lsrk').write_text(observed_source()+'\n'+Path('pixel.lsrk').read_text()+'\n'+Path('response.lsrk').read_text())
    out=json.loads(run([laser,'build','shot.lsrk','--release','--lean','--static-lib','./libshot.a',
                        '--emit-abi','./abi','--symbol-prefix','appleshot_','--json']))
    assert out['ok'] and out['verification_mode']=='lean4'
    record['build']={k:v for k,v in out.items() if k in ('lsri_hash','verification_mode','ir_hash','opt','lean_approved','lean_residual')}
    record['lean']={'approved':out['lean_approved'],'residual':out['lean_total']-out['lean_approved']}
    branches.build(work,laser,run,record)
    if 'APPLE_LIBRARIES' in os.environ:
        Path(os.environ['APPLE_LIBRARIES']).write_text(str(work/'libshot.a')+'\n'+str(work/'libbranches.a')+'\n')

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
    for name in ['snapshot_cases.inc','projection.inc','shot_vectors.rs','shot_offsets.rs','shot_document.inc','shot_native.rs','shot_catalogue.rs']:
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

def catalogue():
    path=tree/'apple/examples/shot_catalogue.rs'
    path.write_text(f'#[path="{work}/abi/shot.rs"] mod shot;\n'+(here/'oracle/catalogue.rs').read_text())
    run(['cargo','build','--offline','--locked','-p','exact-apple-session','--features','gestures','--example','shot_catalogue'],tree)
    binary=Path(os.environ['CARGO_TARGET_DIR'])/'debug/examples/shot_catalogue'
    tables,queries=map(int,run([binary],tree).split())
    assert tables>0 and queries>=tables*14
    record['catalogue']=dict(tables=tables,tiers=queries,membership=tables*7)
    print('Catalogue',record['catalogue'],flush=True)

def generated():
    count=4096 if mode==['adapter'] else 1000000
    branches.floats(work,src,here,run,count,record)
    branches.overflow(work,src,here,run,record)
    (work/'abi/points.rs').write_text(points.driver(here/'oracle',src))
    run(['rustc','--edition=2021','-O','-Awarnings','abi/points.rs','-L','.','-lstatic=shot','-o','points'])
    probes,hits=map(int,run(['./points',str(count)]).split())
    assert probes==count and 0<hits<count
    record['observations']=dict(frames=count,coordinate_words=count*82,hits=hits,misses=count-hits)
    print(record['observations'],flush=True)
    path=tree/'apple/examples/shot_offsets.rs'
    path.write_text(f'#[path="{work}/abi/shot.rs"] mod shot;\n'+(here/'oracle/offsets.rs').read_text().replace('1_000_000',str(count)))
    run(['cargo','build','--offline','--locked','-p','exact-apple-session','--features','gestures','--example','shot_offsets'],tree)
    counts=run([target/'debug/examples/shot_offsets'],tree).split()
    total,accepted,refused,boundaries=map(int,counts)
    assert total==count and accepted+refused==total and accepted and refused
    assert boundaries==1+total//16
    record['offset_documents']=dict(total=total+boundaries,accepted=accepted+boundaries,refused=refused,rounding=boundaries)
    print(record['offset_documents'],flush=True)

def exercise():
    path=here/'oracle/vectors.txt'
    owner=extra.branches()
    imports,core=owner.split('// The arena',1)
    text=imports.splitlines()[1]+'\n'+observed_source()+'\n'+extra.pixel(join=False)+'\n// The arena'+core+'\n'+extra.response().split('\n',1)[1]+'\n'+replay.tests(path)+'\n'+program.private()+'\n'+document.tests(path)+'\n'+render.tests()+'\n'+regressions.all_tests()+'\n'+Path('oracle/catalogue.lsrk').read_text()
    (work/'exercise.lsrk').write_text(text)
    native=json.loads(run([laser,'test','exercise.lsrk','--pilot-fuel','200000000','--native-timeout-ms','3600000','--json']))
    assert native['ok'] and native['passed']==text.count('pub fn test_apple_')
    assert set(native['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    assert native['fuel_exhausted']==0
    assert [(e['path'],e['status']) for e in native['entries']]==[('exercise.lsrk','complete')]
    record['native']={k:v for k,v in native.items() if k!='entries'}
    run([laser,'build','exercise.lsrk','--target=wasm32','--release','--lean','-o','exercise.wasm'])
    record['wasm']=int(run(['node',here.parent/'oracle/wasm.js','exercise.wasm']))
    assert record['wasm']==native['passed']

def native():
    record['rustflags']=os.environ['RUSTFLAGS']
    record['rustc']=run(['rustc','--version']).strip()
    prepare()
    shutil.copyfile(here/'oracle/native.rs',tree/'apple/examples/shot_native.rs')
    binary=target/'apple-native/debug/examples/shot_native'
    try:
        for phase in ['stock','adapted']:
            if phase=='adapted':
                overlay.install(here,tree,work)
                selected=bypass.instrument(work,tree,True)
            out=run(['cargo','test','--offline','--locked','-p','exact-apple-session',
                     '--features','gestures','--lib','snapshot'],tree)
            passed=sorted(re.findall(r'^test (\S+) \.\.\. ok$',out,re.M))
            record[phase]=passed
            image=run(['cargo','test','--offline','--locked','-p','exact-apple-images','--features','gestures',
                       '--test','gesture_reorder_abi'],tree)
            cases=sorted(re.findall(r'^test (\S+) \.\.\. ok$',image,re.M))
            assert 'image_snapshot_reorder_sync_cross_crate_abi_empty_and_populated' in cases
            record[phase+'_image']=cases
            run(['cargo','build','--offline','--locked','-p','exact-apple-session','--features','gestures',
                 '--example','shot_native'],tree)
            transcript=run([binary],tree)
            record[phase+'_observed']=transcript.splitlines()
            if phase=='stock':
                expected=transcript
            else:
                catalogue()
                assert transcript==expected,(transcript,expected)
                bypass.check(binary,work,expected,record,selected)
            print(phase,len(passed),flush=True)
            assert sum(name.startswith('snapshot_tests::') for name in passed)==8
            assert 'snapshot::only_tied_active_titles_need_reading_order' in passed
            for path in ('snapshot_tests.rs','tests.rs'):
                assert (tree/'apple/src'/path).read_bytes()==(src/'apple/src'/path).read_bytes()
        assert record['stock']==record['adapted']
    finally:
        restore()
    (here/'native-evidence.json').write_text(json.dumps(record,indent=2)+'\n')

def main():
    if mode[:1]==['mutate']:
        return subprocess.run([sys.executable,'-B','oracle/mutate.py',*mode[1:]],check=True)
    assert mode in ([],['bench'],['build'],['refresh'],['replay'],['adapter'],['faults'],['native'])
    if mode in ([],['native'],['adapter'],['refresh']):
        bypass.preflight(here,src,work,record)
    build()
    if mode==['build']: return
    if mode==['bench']:
        shutil.copyfile(here/'oracle/bench.rs',work/'abi/bench.rs')
        run(['rustc','--edition=2021','-O','-Awarnings','abi/bench.rs','-L','.','-lstatic=shot','-o','bench'])
        result=run(['./bench'])
        print(result,end='')
        (here/'oracle/bench.csv').write_text(result)
        return
    if mode==['native']: return native()
    if mode==['faults']: return faults.check(work,laser,run,record)
    if mode!=['replay']:
        prepare()
        try:
            integration('stock')
            if mode in ([],['refresh']): stock=full.suites(tree,work,run,record,'stock')
            # A prior lead build can have the same Cargo build-script unit.
            # Restrict invalidation to this package in the lane's scratch target.
            run(['cargo','clean','--offline','--locked','-p','exact-apple-session'],tree)
            overlay.install(here,tree,work)
            selected=bypass.instrument(work,tree)
            integration('adapted')
            if mode in ([],['refresh']):
                adapted=full.suites(tree,work,run,record,'adapted')
                assert adapted==stock and record['stock_full']==record['adapted_full']
                record['rung3']=all(record[p+'_full']['exit']==0 for p in ('stock','adapted'))
            catalogue()
            generated()
            bypass.check(target/'debug/examples/shot_vectors',work,(here/'oracle/vectors.txt').read_text(),record,selected)
        finally: restore()
    if mode==['adapter']: return
    exercise()
    faults.check(work,laser,run,record)
    if mode in ([],['refresh']): record['mutations']=sweeps.verify()
    if mode in ([],['refresh']): (here/'evidence.json').write_text(json.dumps(record,indent=2)+'\n')
    print(record['native']['passed'],'per arm,',record['wasm'],'Wasm',flush=True)

if __name__=='__main__': main()
