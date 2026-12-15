import os, shutil, hashlib
from pathlib import Path
from bench import binding

HERE=Path(__file__).parent

def adapt(ws,command,core):
    old={}
    for name in ['lib.rs','space.rs','child_list.rs','lanes.rs','list_wire.rs']:
        path=ws.OUT/'adapted/layout/api/src'/name
        if path.is_file(): old[path]=(path.read_bytes(),path.stat().st_mtime_ns)
    work=ws.mirror('adapted')
    src=work/'layout/api/src'
    with (src/'lib.rs').open('a') as f:
        f.write('\nmod list_wire;\n')
    shutil.copyfile(HERE.parent/'wire.rs',src/'list_wire.rs')
    path=src/'space.rs'
    orig=path.read_text()
    values=orig[orig.index('#[derive(Clone, Copy, Debug, Default, Eq)]'):orig.index('impl ConstraintSpace')]
    values+=orig[orig.index('#[derive',orig.index('impl Hash for ConstraintSpace')):orig.index('/// Values by id')]
    path.write_text((HERE/'space.rs').read_text().replace('// VALUES',values))
    path=src/'lanes.rs'
    orig=path.read_text()
    values=orig[orig.index('/// Stride'):orig.index('/// Persistent chunked')]
    values+=orig[orig.index('/// Sparse checkpoint'):orig.index('pub(crate) trait LanesTable')]
    path.write_text((HERE/'lane_view.rs').read_text().replace('// VALUES',values))
    shutil.copyfile(HERE/'child_list.rs',src/'child_list.rs')
    # Cargo cannot track --extern. Rustdoc also requires the exact Rust
    # crate identity, which may change even when the K archive is stable.
    flags=f'-Ldependency={ws.OUT} '+binding(command,ws.OUT,ws.RUST)
    with (src/'lib.rs').open('a') as f:
        for name in ('liblists.a', 'liblists_k.rlib'):
            f.write('// '+hashlib.sha256((ws.OUT/name).read_bytes()).hexdigest()+'\n')
    for path,(prior,stamp) in old.items():
        if prior==path.read_bytes(): os.utime(path,ns=(stamp,stamp))
    for package in ('api','grid'):
        for file in (ws.RUST/f'layout/{package}/tests').rglob('*.rs'):
            assert file.read_bytes()==(work/file.relative_to(ws.RUST)).read_bytes()
    host = next(x.split()[1] for x in command('rustc','-vV',cwd=work).splitlines() if x.startswith('host:'))
    target = host.upper().replace('-', '_')
    env={f'CARGO_TARGET_{target}_RUSTFLAGS':flags,'RUSTDOCFLAGS':flags}
    cmd=['cargo','test','--offline','--locked','-p','exact-layout','--test','publication']
    debug=command(*cmd,cwd=work,env={**os.environ,**env,'CARGO_TARGET_DIR':str(ws.OUT/'target-adapted')})
    print(debug)
    assert '6 passed' in debug
    results=[ws.suite(work,p,'--','--include-ignored',env=env) for p in ('exact-layout','exact-layout-grid')]
    env={**os.environ,**env,'CARGO_TARGET_DIR':str(ws.OUT/'target-adapted')}
    tree=command('cargo','tree','--offline','--locked','-p','exact-layout-grid',cwd=work,env=env)
    assert str(work/'layout/api') in tree,tree
    args=core.rust(work,env=env)+['-Cembed-bitcode=yes','-Clto=thin']
    command('rustc',*args,f'-Ldependency={ws.OUT}',HERE.parent/'make.rs','-o',ws.OUT/'recheck',cwd=ws.RUST)
    check=ws.OUT/'recheck-output'
    check.mkdir(exist_ok=True)
    for name in ['inputs','placed']:
        shutil.copyfile(ws.OUT/name,check/name)
    command(ws.OUT/'recheck',cwd=check)
    for name in ['cases','hashes','children','groups','lanes','intern','drain']:
        assert (check/name).read_bytes()==(ws.OUT/name).read_bytes(),name
    print('Adapter reproduced all seven Rust vector streams')
    return results+[dict(command=' '.join(cmd),passed=6,failed=0,ignored=0)]
