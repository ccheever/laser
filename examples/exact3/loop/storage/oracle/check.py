import hashlib, json, os, platform, re, shutil, subprocess, sys, tempfile
from pathlib import Path
import traces

root = Path.cwd()
work = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'storage'
tree = Path(os.environ['RUST_TREE']).resolve()
laser = os.environ['LASER']
mode = sys.argv[1:] or ['check']
data = Path('oracle/vectors.json')
commands = []

def run(cmd, cwd=root, reject=False, **env):
    cmd = list(map(str,cmd))
    name=' '.join(cmd).replace(laser,'laser').replace(str(work),'$WORK').replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR')
    if cmd[0]=='rustc' and '--extern' in cmd:
        name='rustc --edition=2021 -O bench.rs --extern regex=$CARGO_REGEX $CARGO_DEP_PATHS -L. -lstatic=storage -o bench'
    if 'LO_STORAGE_DISABLE' in env: name='LO_STORAGE_DISABLE='+env['LO_STORAGE_DISABLE']+' '+name
    if 'LO_STORAGE_ANSWER' in env: name='LO_STORAGE_ANSWER='+env['LO_STORAGE_ANSWER']+' '+name
    commands.append(name)
    print(commands[-1],flush=True)
    p = subprocess.run(cmd,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE,
                       env=dict(os.environ,**env))
    if bool(p.returncode) != reject:
        print(p.stdout[-2500:],p.stderr[-2500:])
        raise RuntimeError(p.returncode)
    return p.stdout+p.stderr if reject else p.stdout

def overlay(kind):
    dest = work / kind
    dest.mkdir(exist_ok=True)
    for p in tree.iterdir():
        if p.name not in ('.git','loop','target') and not (dest/p.name).is_symlink():
            (dest/p.name).symlink_to(p)
    if (dest/'loop').exists():
        shutil.rmtree(dest/'loop')
    src=tree/'loop'
    dst=dest/'loop'
    def link_dir(a,b,children):
        b.mkdir()
        for item in a.iterdir():
            if item.name in children:
                link_dir(item,b/item.name,children[item.name])
            elif item.name in ('build.rs','logs.rs','storage.rs','lib.rs','hourly.rs'):
                shutil.copyfile(item,b/item.name)
            else:
                (b/item.name).symlink_to(item)
    link_dir(src,dst,{'src':{'hourly':{}}})
    return dest

cargo = ['cargo','test','--offline','--locked','-p','exact-loop']

def harvest():
    dest = overlay('reference')
    (work/'vectors.json').unlink(missing_ok=True)
    (work/'walk.json').unlink(missing_ok=True)
    folder = dest/'loop/src/hourly'
    with (folder/'logs.rs').open('a') as f:
        f.write('\n'+Path('oracle/harvest.rs').read_text())
    with (folder/'storage.rs').open('a') as f:
        f.write('\n'+Path('oracle/walk.rs').read_text())
    result = run(cargo+['--config','profile.test.package.exact-loop.codegen-units=15','--lib','--','storage_vectors'], dest, STORAGE_WALK=str(work/'walk.json'), STORAGE_VECTORS=str(work/'vectors.json'))
    assert '2 passed' in result,result
    v=json.dumps(json.loads((work/'vectors.json').read_text())+json.loads((work/'walk.json').read_text()),ensure_ascii=False,separators=(',',':')).encode()
    if mode==['record']:
        data.write_bytes(v)
    assert v==data.read_bytes()

from vectors import tests,stage

def check_k(folder,build_only=False):
    source = sweep.source(folder)
    (folder/'storage.lsrk').write_text(source)
    builds={}
    for name,flags in [('native',['--emit-abi','abi','--static-lib','libstorage.a']),('wasm32',['--target=wasm32','-o','storage.wasm'])]:
        r=json.loads(run([laser,'build','storage.lsrk','--release','--lean',*flags,'--json'],folder))
        assert r['ok'] and r['verification_mode']=='lean4'
        builds[name]=dict(approved=r['lean_approved'],residual=r['lean_total']-r['lean_approved'])
    if build_only: return builds
    replay=sweep.extra_tests()+'\n'+Path('oracle/errors.lsrk').read_text()+'\n'+Path('oracle/replay.lsrk').read_text()+'\n'+'\n'.join(tests())
    def play(src, reject=False):
        (folder/'replay.lsrk').write_text(src+'\n'+replay+'\n')
        r=json.loads(run([laser,'test','replay.lsrk','--pilot-fuel','50000000','--json'],folder,reject))
        assert not r['entry_errors'] and len(r['entries'])==1 and r['entries'][0]['status']=='complete'
        assert r['entries'][0]['path'].endswith('replay.lsrk')
        if reject:
            assert not r['ok'] and r['failed']>0
        else:
            assert all(case['status']=='passed' for case in r['entries'][0]['tests'])
            assert r['ok'] and r['passed']==replay.count('fn test_lo_storage_') and len(r['arms'])==3
        return r
    r=play(source)
    mutations=['%2F','timed-out']
    for m in mutations:
        assert m in source
        play(source.replace(m,m[:-1]+'X',1),True)
    return builds,dict(tests=r['passed'],arms=r['arms'],mutations=len(mutations))

def dependencies():
    base=max(p for p in Path('../../base/snapshot').iterdir() if p.name.isdigit())
    for src in Path('vendor/base').glob('*.lsrk'):
        assert src.read_bytes()==(base/src.name).read_bytes(),src
        print(src,'snapshot',base.name,flush=True)
    return base.name

def identity():
    version=run([laser,'--version'])
    pin=run(['git','rev-parse','HEAD'],tree).strip() if (tree/'.git').exists() else os.environ['EXACT3_PIN']
    ev=dict(host=platform.platform(),exact3=pin,laser=re.search(r'git=(\w+)',version)[1],
            rustc=run(['rustc','--version']).strip(),commands=commands,passed=False)
    assert ev['laser']==os.environ.get('LASER_PIN',ev['laser'])
    assert (tree/'rust-toolchain.toml').read_text().split('"')[1] in ev['rustc']
    ev['base']=dependencies()
    ev['group']='storage'
    ev['inputs']=sweep.fingerprint()
    return ev

def full(ev):
    run(['rustc','--edition=2021','-O','oracle/debug.rs','-o',work/'escape_table'])
    assert run(['./escape_table'],work)==Path('debug_table.lsrk').read_text()
    ev['rung1'],ev['rung2']=check_k(work)
    ev['rung2']['sweep']=sweep.verify()
    import watch
    ev['rung2']['termination']=watch.verify()
    harvest()
    ev['vectors']=len(json.loads(data.read_text()))
    measure.compile_driver(tree,work,run)
    ev['rung2']['generated_sets']=int(run(['./bench','generate'],work))
    assert ev['rung2']['generated_sets']==1_000_000
    ref=integrate.original_cases(cargo,tree,run)
    import planning
    ev["loader"]=planning.build(work,run)
    actual,dest,entries,calls=integrate.adapter_cases(cargo,work,overlay,tree,run)
    rejected=integrate.bypasses(dest,entries,cargo,run)
    ev['planning']=planning.controls(cargo,integrate.profile,dest,run,calls,tree,overlay)
    ev['rung3']=integrate.evidence(ref,actual,rejected,tree,run)
    assert ev['inputs']==sweep.fingerprint()
    ev['passed']=True

if __name__=='__main__':
    import integrate,measure,sweep
    if not __debug__: raise RuntimeError("Assertions required")
    assert mode in (['bench'],['walk-bench'],['check'],['replay'],['record'])
    ev=identity()
    if mode==['bench']:
        check_k(work,True)
        measure.compile_driver(tree,work,run)
        samples=measure.bench(work)
        Path('bench.json').write_text(json.dumps(dict(samples=samples,laser=ev['laser'],rustc=ev['rustc'],exact3=ev['exact3']),indent=2)+'\n')
    elif mode==['walk-bench']:
        import walk_bench
        check_k(work,True)
        binaries=walk_bench.build(work,tree,cargo,run,overlay)
        samples=walk_bench.measure(binaries)
        Path('walk-bench.json').write_text(json.dumps(dict(samples=samples,laser=ev['laser'],rustc=ev['rustc'],exact3=ev['exact3']),indent=2)+'\n')
    elif mode==['record']:
        harvest()
    elif mode==['replay']:
        print(check_k(work))
    else:
        try:
            full(ev)
        except Exception as exc:
            ev['failure']=str(exc)
            raise
        finally:
            Path('evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
