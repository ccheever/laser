import os, shutil, hashlib, re, subprocess, tempfile
from pathlib import Path
from bench import binding
from adapter.matrix import compare

HERE=Path(__file__).parent

def prepare(ws,command,core):
    old={}
    for name in ['lib.rs','space.rs','child_list.rs','lanes.rs','list_wire.rs']:
        path=ws.OUT/'adapted/layout/api/src'/name
        if path.is_file(): old[path]=(path.read_bytes(),path.stat().st_mtime_ns)
    work=ws.mirror('adapted')
    src=work/'layout/api/src'
    with (src/'lib.rs').open('a') as f:
        f.write('\nmod list_wire;\n')
        f.write((HERE/'private.rs').read_text())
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
    entries=[]
    flags=f'-Ldependency={ws.OUT} '+binding(command,ws.OUT,ws.RUST,entries)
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
    env={**os.environ,**env,'CARGO_TARGET_DIR':str(ws.OUT/'target-adapted')}
    return work,env,entries

def adapt(ws,command,core):
    work,env,entries=prepare(ws,command,core)
    tree=command('cargo','tree','--offline','--locked','-p','exact-layout-grid',cwd=work,env=env)
    assert str(work/'layout/api') in tree,tree
    args=core.rust(work,env=env)
    command('rustc',*args,'--cfg','lists_adapter',f'-Ldependency={ws.OUT}',HERE.parent/'make.rs','-o',ws.OUT/'recheck',cwd=ws.RUST)
    check=ws.OUT/'recheck-output'
    check.mkdir(exist_ok=True)
    for name in ['inputs','placed']:
        shutil.copyfile(ws.OUT/name,check/name)
    command(ws.OUT/'recheck',cwd=check)
    streams=['cases','hashes','children','groups','lanes','intern','drain','audit']
    for name in streams:
        assert (check/name).read_bytes()==(ws.OUT/name).read_bytes(),name
    print('Adapter reproduced all',len(streams),'Rust vector streams')
    streams_trace=trace_streams(ws,streams)
    refused={}
    for name in entries:
        with tempfile.TemporaryDirectory(dir=ws.OUT) as tmp:
            d=Path(tmp)
            for file in ['inputs','placed']:
                shutil.copyfile(ws.OUT/file,d/file)
            result=subprocess.run([ws.OUT/'recheck'],env={**os.environ,'LISTS_SKIP':name},
                                  cwd=d,capture_output=True,timeout=90)
            diffs=[f for f in streams if not (d/f).exists() or (d/f).read_bytes()!=(ws.OUT/f).read_bytes()]
            assert result.returncode or diffs,('skipping K survived',name)
            refused[name]=dict(exit=result.returncode,differences=diffs)
    print('Rejected',len(refused),'skipped K entries')
    cmd=['cargo','test','--offline','--locked','-p','exact-layout','--test','publication']
    debug=command(*cmd,cwd=work,env={**os.environ,**env,'CARGO_TARGET_DIR':str(ws.OUT/'target-adapted')})
    print(debug)
    counts=re.findall(r'test result: ok. (\d+) passed; (\d+) failed; (\d+) ignored',debug)
    assert counts and all(int(p)>0 and int(f)==int(i)==0 for p,f,i in counts)
    results=[ws.suite(work,p,'--','--include-ignored',env=env) for p in ('exact-layout','exact-layout-grid')]
    matrix=compare(ws,command,core,work,env)
    matrix['abi_streams']=streams_trace
    if os.environ.get('LISTS_ABI_RECORD'):
        matrix['abi_suite']=trace_suite(ws,work,env)
    return results+[dict(command=' '.join(cmd),passed=sum(int(p) for p,_,_ in counts),failed=0,ignored=0)],refused,compare_edges(ws,command,core,work,env),matrix

def trace_streams(ws,streams):
    # The same relinked run, recorded for K to replay: the space, lane and
    # child entries it calls, each kept to LISTS_ABI_CAP bytes. The traced
    # run must still reproduce every Rust stream.
    import lzma
    with tempfile.TemporaryDirectory(dir=ws.OUT) as tmp:
        d=Path(tmp)
        for file in ['inputs','placed']:
            shutil.copyfile(ws.OUT/file,d/file)
        path=ws.OUT/'abi-streams'
        path.write_bytes(b'')
        subprocess.run([ws.OUT/'recheck'],cwd=d,check=True,timeout=900,
                       env={**os.environ,'LISTS_ABI_TRACE':str(path),'LISTS_ABI_CAP':'24000'})
        for name in streams:
            assert (d/name).read_bytes()==(ws.OUT/name).read_bytes(),('traced run',name)
    data=path.read_bytes()
    committed=HERE.parent/'abi-streams.xz'
    if os.environ.get('LISTS_ABI_RECORD'):
        committed.write_bytes(lzma.compress(data,preset=9|lzma.PRESET_EXTREME))
    assert data==lzma.decompress(committed.read_bytes()),'stream ABI trace differs from the committed one'
    print('Stream ABI trace',len(data),'bytes')
    return dict(bytes=len(data),sha256=hashlib.sha256(data).hexdigest())

def trace_suite(ws,work,env):
    # The grid suite on one thread, recorded for K to replay with each entry
    # kept to LISTS_ABI_CAP bytes per test binary. Hash map order makes the
    # call order differ between runs, so the committed trace is recorded
    # once (LISTS_ABI_RECORD) from a passing run and every check replays it.
    import lzma
    path=ws.OUT/'abi-suite'
    path.write_bytes(b'')
    p=subprocess.run(['cargo','test','--offline','--locked','--release','-p','exact-layout-grid','--',
                      '--include-ignored','--test-threads=1'],cwd=work,stdout=subprocess.PIPE,
                     stderr=subprocess.STDOUT,text=True,env=dict(env,LISTS_ABI_TRACE=str(path),LISTS_ABI_CAP='6000'))
    counts=re.findall(r'test result: ok. (\d+) passed; (\d+) failed',p.stdout)
    assert p.returncode==0 and counts and sum(int(x) for x,_ in counts)>0, p.stdout[-2000:]
    data=path.read_bytes()
    (HERE.parent/'abi-suite.xz').write_bytes(lzma.compress(data,preset=9|lzma.PRESET_EXTREME))
    print('Grid suite ABI trace recorded',len(data),'bytes')
    return dict(bytes=len(data),passed=sum(int(x) for x,_ in counts))

def compare_edges(ws,command,core,work,adapted_env):
    # A separate release build lets the comparison inspect panic payloads.
    # The main eight streams retain the workspace's panic=abort setting.
    runs={}
    expected=(HERE.parent/'flags.txt').read_text()
    for arm,src,settings in [('rust',ws.RUST,os.environ),('k',work,adapted_env)]:
        env={**settings,'CARGO_PROFILE_RELEASE_PANIC':'unwind'}
        args=[x for x in core.rust(src,env=env) if x!='-Cpanic=abort']
        if arm=='k': args.extend(['--cfg','lists_adapter'])
        binary=ws.OUT/('edges-'+arm)
        command('rustc',*args,'-Cpanic=unwind',
                f'-Ldependency={ws.OUT}',HERE.parent/'flags.rs','-o',binary,cwd=src)
        actual=command(binary)
        (ws.OUT/(arm+'.edge')).write_text(actual)
        assert actual==expected, ('formatter or unwind mismatch',arm)
        rows=command(binary,'churn')
        print(arm,'items, live references, digest, break us, total us\n'+rows)
        runs[arm]=[line.split() for line in rows.splitlines()]
    assert [r[:3] for r in runs['rust']]==[r[:3] for r in runs['k']]
    assert [int(r[0]) for r in runs['k']]==[100000,200000,400000,800000,1000000]
    traces={r[0]:hashlib.sha256((ws.OUT/('churn-'+r[0]+'.bin')).read_bytes()).hexdigest() for r in runs['rust']}
    return dict(churn_sha256=traces,flags_sha256=hashlib.sha256(expected.encode()).hexdigest(),
                churn_columns=['items_per_kind','live_refs','digest','break_us','total_us'],churn=runs)
