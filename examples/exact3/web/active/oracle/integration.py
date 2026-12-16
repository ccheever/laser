import filecmp, instrument, hashlib, os, re, shutil, tempfile, active
from pathlib import Path

D=Path(os.environ["TMPDIR"])
root=Path(os.environ["RUST_TREE"]) if os.environ.get("RUST_TREE") else None
tree=D/"tree"
web=tree/"web"
src=web/"src"

def reset():
    if not tree.exists():
        shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    for file in ['Cargo.toml','build.rs','src/auth.rs','src/active.rs','src/live_replies.rs','src/lib.rs']:
        original=(root/'web'/file).read_bytes()
        if (web/file).read_bytes()!=original:
            (web/file).write_bytes(original)
    for path in ['src/auth_tests.rs','tests/account_admission.rs','tests/reply_mount.rs','tests/request_retirement_1247.rs']:
        assert (web/path).read_bytes()==(root/'web'/path).read_bytes()

def canonical(answers):
    # Keep empty bytes distinct without committing trailing whitespace.
    return b''.join(b' '.join(field or b'-' for field in row.split(b' '))+b'\n'
                    for row in answers.splitlines())

def harvest(run,record):
    reset()
    os.environ["AUTH_CASES"]=str(D/'auth-cases.jsonl')
    os.environ['WALK_VECTORS']=str(D/'walks.tsv')
    os.environ['ACTIVE_VECTORS']=str(D/'web.tsv')
    os.environ.update(REPLY_OUTPUT=str(D/'rust-reply.bin'), REPLY_COUNTS=str(D/'reference-counts'))
    os.environ["OWNER_OUTPUT"]=str(D/"rust.tsv")
    with (src/'auth.rs').open('a') as f:
        f.write('\n'+Path('oracle/paired.rs').read_text())
        f.write('\n'+Path('oracle/replies.rs').read_text())
        f.write(Path('oracle/harvest.rs').read_text())
        f.write('\n'+Path('oracle/auth_cases.rs').read_text())
    result=run('cargo','test','--offline','--locked','-p','exact-static-web','--lib','web_active_',cwd=tree)
    assert '4 passed' in result
    data=(D/'auth-cases.jsonl').read_bytes()
    if record: Path('oracle/auth-cases.jsonl').write_bytes(data)
    assert data==Path('oracle/auth-cases.jsonl').read_bytes()
    file=Path('oracle/web.tsv')
    answers=canonical((D/'web.tsv').read_bytes())
    assert file.read_bytes()==answers
    walks=(D/'walks.tsv').read_bytes()
    path=Path('oracle/walks.tsv')
    if record: path.write_bytes(walks)
    assert path.read_bytes()==walks
    return dict(auth=len(data.splitlines()),web=len(answers.splitlines()),walk=len(walks.splitlines()))

def install(run):
    reset()
    os.environ.update(ACTIVE_REPLIES=instrument.instrument(D,"reply_store","reply."), ACTIVE_PAGE=instrument.instrument(D,'active_store','page.'), ACTIVE_BINDINGS=instrument.instrument(D,'publication'), ACTIVE_DIR=str(D))
    run('rustc','--edition=2021','--crate-type=rlib','--crate-name','active_bindings','-O',
        'oracle/adapter/lib.rs','-L',D,'-lstatic=publication','-lstatic=page','-lstatic=reply','-o',D/'libactive_bindings.rlib')
    (web/'Cargo.toml').write_text((web/'Cargo.toml').read_text().replace('[package]','[package]\nbuild = "active_build.rs"'))
    shutil.copyfile('oracle/adapter/reader.c',D/'reader.c')
    shutil.copyfile('oracle/adapter/cargo.rs',web/'active_build.rs')
    run('rustc','--edition=2021','-O','oracle/adapter/build.rs','-L',D,'-o',D/'active_build')
    run('rustc','--edition=2021',root/'web/build.rs','-o',D/'reference')
    out=D/'reference_out'
    out.mkdir(exist_ok=True)
    os.environ.update(OUT_DIR=str(out),RUSTC=shutil.which('rustc'))
    trace=D/'reference.trace'
    trace.unlink(missing_ok=True)
    os.environ['ACTIVE_BUILD_TRACE']=str(trace)
    directives=run(D/'reference',cwd=web)
    assert not trace.exists(), 'stock reference should fail K call gate'
    original=(out/'reader.wasm').read_bytes()
    (out/'reader.wasm').unlink()
    (out/'libexact_markdown.rlib').unlink()
    assert run(D/'active_build','0',cwd=web)==directives
    assert (out/'reader.wasm').read_bytes()==original
    counts=dict(row.split() for row in trace.read_text().splitlines())
    assert int(counts['web_active_build'])==8 and int(counts['web_active_build_payload'])>=4
    del os.environ['ACTIVE_BUILD_TRACE']
    (D/'cargo.trace').unlink(missing_ok=True)
    import build_cases
    assert build_cases.failures(D,D/'active_build','0')==build_cases.vectors(D)
    assert build_cases.environment(D,D/'active_build','0')==build_cases.environment(D,D/'reference')
    del os.environ['OUT_DIR']
    (src/'active.rs').write_text(active.adapt((root/'web/src/active.rs').read_text()))
    for name in ['auth.rs','live_replies.rs']:
        p=Path('oracle/adapter')/name
        if p.exists(): shutil.copyfile(p,src/name)

def compare_owners(run):
    os.environ.update(REPLY_OUTPUT=str(D/'linked-reply.bin'), REPLY_COUNTS=str(D/'linked-counts'), REPLY_TRACE=str(D/'reply-calls.tsv'))
    import auth_guard
    cases,names=auth_guard.branches(root,src)
    os.environ.update(AUTH_CASES=str(D/'linked-auth.jsonl'), AUTH_TRACE=str(D/'auth-calls.tsv'), AUTH_SWAPS=str(D/'auth-swaps'))
    expected=(D/'rust.tsv').read_bytes()
    os.environ.update(OWNER_OUTPUT=str(D/'linked.tsv'), BYTE_OUTPUT=str(D/'byte-totals'), CALL_OUTPUT=str(D/'calls.tsv'))
    with (src/'auth.rs').open('a') as f:
        paired=Path('oracle/paired.rs').read_text()
        paired=paired.replace('let mut answers', 'k::trace(""); let mut answers')
        paired=paired.replace('std::fs::write(std::env::var_os("OWNER_OUTPUT")',
            'std::fs::write(std::env::var_os("CALL_OUTPUT").unwrap(),k::finish()).unwrap(); std::fs::write(std::env::var_os("OWNER_OUTPUT")')
        replies=Path('oracle/replies.rs').read_text().replace('let mut file', 'k::trace(""); let mut file',1)
        replies=replies.replace('    file.flush()', '    std::fs::write(std::env::var_os("REPLY_TRACE").unwrap(),k::finish()).unwrap(); file.flush()')
        for case in [paired,replies,cases,Path('oracle/bytes.rs').read_text(),Path('oracle/negative.rs').read_text()]:
            f.write('\n'+case)
    result=run('cargo','test','--offline','--locked','-p','exact-static-web','--lib','web_active_',cwd=tree)
    shutil.copyfile('oracle/adapter/auth.rs',src/'auth.rs')
    counts=dict(row.split() for row in (D/'cargo.trace').read_text().splitlines())
    assert int(counts['web_active_build'])==6 and int(counts['web_active_build_payload'])>=3
    assert '5 passed' in result
    assert (D/'linked-auth.jsonl').read_bytes()==Path('oracle/auth-cases.jsonl').read_bytes()
    swaps=(D/'auth-swaps').read_text().splitlines()
    assert swaps==names
    trace=(D/'auth-calls.tsv').read_text()
    assert trace==Path('oracle/auth-calls.tsv').read_text(),trace
    assert filecmp.cmp(D/'rust-reply.bin',D/'linked-reply.bin',shallow=False)
    assert (D/'reference-counts').read_bytes()==(D/'linked-counts').read_bytes()
    accepted,rejected=map(int,(D/'linked-counts').read_text().split())
    assert accepted+rejected==48
    actual=(D/'linked.tsv').read_bytes()
    assert len(expected.splitlines())==48
    if actual!=expected:
        i=next((i for i,(a,b) in enumerate(zip(expected,actual)) if a!=b),min(len(actual),len(expected)))
        raise AssertionError((i,expected[max(0,i-60):i+80],actual[max(0,i-60):i+80]))
    calls=(D/'calls.tsv').read_text()
    replies=(D/'reply-calls.tsv').read_text()
    assert Path('oracle/reply-calls.tsv').read_text()==replies,replies
    assert Path('oracle/calls.tsv').read_text()==calls, calls
    ok,bad,words=map(int,(D/'byte-totals').read_text().split())
    assert ok+bad==1000000 and ok and bad
    return dict(build=dict(entries=1,refused=1,stock_trace_absent=True,cargo_build=counts),reader_sha256=hashlib.sha256((D/'webactive.wasm').read_bytes()).hexdigest(),
                auth=dict(entries=len(names),refused=len(swaps),post_call_changes_detected=len(swaps),substitutions=swaps,
                    calls={k:int(v) for k,v in (r.split() for r in trace.splitlines())}),
                generated=len(expected.splitlines()),sha256=hashlib.sha256(expected).hexdigest(),
                calls=dict((k,int(v)) for k,v in (r.split() for r in calls.splitlines())),
                replies=dict(accepted=accepted,refused=rejected,generated=1000000,sha256=hashlib.sha256((D/'linked-reply.bin').read_bytes()).hexdigest(),
                    calls=dict((k,int(v)) for k,v in (r.split() for r in replies.splitlines()))),
                substitutions=['page.project','web_active_event_shape','reply.contains','web_active_replies_enabled'],
                bytecode=dict(accepted=ok,refused=bad,instructions=words))

def tests(run,full=False):
    from suites import run_suites
    install(run)
    paired=compare_owners(run)
    result=run_suites(D,tree,full,Path("integration.json") if full else D/"focused.json")
    result["paired"]=paired
    return result

def commands(run,record):
    run('rustc','--edition=2021','oracle/arguments.rs','-o',D/'arguments')
    run('rustc','--edition=2021',root/'web/build.rs','-o',D/'reference')
    log=D/'compiler.log'
    log.unlink(missing_ok=True)
    old=os.environ.copy()
    try:
        os.environ.update(OUT_DIR=str(D),RUSTC=str(D/'arguments'),ARG_LOG=str(log))
        lines=run(D/'reference',cwd=root/'web').splitlines()+log.read_text().splitlines()
    finally:
        for name in ('OUT_DIR','RUSTC','ARG_LOG'):
            if name in old: os.environ[name]=old[name]
            else: os.environ.pop(name)
    assert len(lines)==4
    answer=''.join(line.encode().hex()+'\n' for line in lines)
    path=Path('oracle/build.tsv')
    if record: path.write_text(answer)
    assert answer==path.read_text()
    return len(lines)
