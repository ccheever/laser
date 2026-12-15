from pathlib import Path
import os, shutil, subprocess, re
def integrate(s,r,run,evidence):
    dest=s/'overlay'
    game=dest/'game'
    game.mkdir(parents=True)
    for base,into,skip in [(r.parents[1],dest,'game'),(r.parent,game,'replay')]:
        for path in base.iterdir():
            if path.name!=skip:
                (into/path.name).symlink_to(path)
    replay=game/'replay'
    shutil.copytree(r,replay)
    src=replay/'src'
    shutil.copy('oracle/adapter/keeper.rs',src)
    def replace(name,old,new):
        f=src/(name+'.rs')
        data=f.read_text()
        assert data.count(old)==1,old
        f.write_text(data.replace(old,new))
    replace('history','self.keeper.list.truncate(1);','self.keeper.release();')
    replace('capsule','let mut h = Hasher::new();\n    h.bytes(bytes);\n    h.finish()','grbindings::ffi::gr_digest(bytes).unwrap()')
    from adapter.replace import apply
    apply(src)
    inputs=[f for f in (r/'tests').rglob('*') if f.is_file()]
    assert all(f.read_bytes()==(replay/f.relative_to(r)).read_bytes() for f in inputs)
    shutil.copy('oracle/adapter/bindings.rs',s)
    bindings=s/'abi/gr.rs'
    def observe(m):
        return m[0]+"""
    std::thread_local! { static OBSERVED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    if !OBSERVED.with(|v| v.replace(true)) { super::record_entry("ENTRY"); }""".replace("ENTRY",m[1])
    code,n=re.subn(r'let st = unsafe \{ laser_(gr_\w+)\([^\n]+\n    LaserError::from_status\(st\)\?;',observe,bindings.read_text())
    assert n>100,n
    bindings.write_text(code)
    run('rustc','--edition=2021','-O','--crate-name','grbindings','--crate-type=rlib',s/'bindings.rs','-L',s,'-lstatic=gr','--out-dir',s,cwd=r)
    os.environ['RUSTFLAGS']=f'--extern grbindings={s}/libgrbindings.rlib -Ldependency={s}'
    os.environ["RUSTDOCFLAGS"]=os.environ["RUSTFLAGS"]
    evidence["example"]=example(s,r,run)
    print(evidence["example"],flush=True)
    counts={}
    for profile,args in [('release',['--release']),('debug',[])]:
        trace=s/(profile+'.tsv')
        os.environ['GR_REPLAY_TRACE']=str(trace)
        log=run('cargo','test','--offline','--locked',*args,'-p','exact-game-replay','-p','exact-game-scenario',cwd=game)
        (s/(profile+'.txt')).write_text(log)
        results=[int(n) for n in re.findall(r'test result: ok. (\d+) passed',log)]
        assert len(results)>=4 and min(results[:2])>0 and sum(results[2:])>0
        counts[profile]={'replay':sum(results[:2]),'scenario':sum(results[2:])}
        seen={}
        for line in trace.read_text().splitlines():
            test,name=line.split('\t')
            seen.setdefault(test,set()).add(name)
        tests=re.findall(r'^test (.+?) \.\.\. ok$',log,re.M)[:sum(results[:2])]
        assert len(tests)==sum(results[:2])
        calls={t:sorted(seen.get(t,set())-{'gr_fault'}) for t in tests}
        evidence.setdefault('runtime',{})[profile]=dict(exports=sorted(set.union(*seen.values())),
            replay_tests=calls,without_observed_export=[t for t,v in calls.items() if not v])
        print(profile,counts[profile],flush=True)
    evidence['integrated']=dict(profiles=counts, unchanged_inputs=len(inputs),
        scope='Selective Rust body replacement only. Remaining Rust owners prevent a crate rung 3 claim.')

def example(s,r,run):
    os.environ["CARGO_PKG_NAME"]="exact-game-replay"
    target=Path(os.environ['CARGO_TARGET_DIR'])/'release'
    shutil.copy('oracle/adapter/example.rs',s/'example_driver.rs')
    args=['rustc','--edition=2021','-O','-Coverflow-checks=yes','-L',s,'-L',f'dependency={target}/deps']
    for d in sorted(target.glob('build/*/*/out')): args+=['-L',f'dependency={d}']
    for k in ['data','core','replay']:
        args+=['--extern',f'exact_game_{k}={target}/libexact_game_{k}.rlib']
    args+=['--extern',f'grbindings={s}/libgrbindings.rlib']
    run(*args,s/'example_driver.rs','-o',s/'example_driver',cwd=r)
    return run(s/'example_driver').strip()
