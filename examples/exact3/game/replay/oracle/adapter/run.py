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
    run('rustc','--edition=2021','-O','--crate-name','grbindings','--crate-type=rlib',s/'bindings.rs','-L',s,'-lstatic=gr','-lstatic=pins','--out-dir',s,cwd=r)
    os.environ['RUSTFLAGS']=f'--extern grbindings={s}/libgrbindings.rlib -Ldependency={s}'
    os.environ["RUSTDOCFLAGS"]=os.environ["RUSTFLAGS"]
    counts={}
    for profile,args in [('release',['--release']),('debug',[])]:
        log=run('cargo','test','--offline','--locked',*args,'-p','exact-game-replay','-p','exact-game-scenario',cwd=game)
        (s/(profile+'.txt')).write_text(log)
        results=[int(n) for n in re.findall(r'test result: ok. (\d+) passed',log)]
        assert len(results)>=4 and min(results[:2])>0 and sum(results[2:])>0
        counts[profile]={'replay':sum(results[:2]),'scenario':sum(results[2:])}
        print(profile,counts[profile],flush=True)
    evidence['integrated']=dict(profiles=counts, unchanged_inputs=len(inputs),
        scope='Selective Rust body replacement only. Remaining Rust owners prevent a crate rung 3 claim.')
