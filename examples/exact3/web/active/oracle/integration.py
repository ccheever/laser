import os, re, shutil, tempfile, active
from pathlib import Path

D=Path(os.environ["TMPDIR"])
root=Path(os.environ["RUST_TREE"])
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
    os.environ['WALK_VECTORS']=str(D/'walks.tsv')
    os.environ['ACTIVE_VECTORS']=str(D/'web.tsv')
    with (src/'auth.rs').open('a') as f:
        f.write(Path('oracle/harvest.rs').read_text())
    result=run('cargo','test','--offline','--locked','-p','exact-static-web','--lib','web_active_vectors',cwd=tree)
    assert '1 passed' in result
    file=Path('oracle/web.tsv')
    answers=canonical((D/'web.tsv').read_bytes())
    assert file.read_bytes()==answers
    walks=(D/'walks.tsv').read_bytes()
    path=Path('oracle/walks.tsv')
    if record: path.write_bytes(walks)
    assert path.read_bytes()==walks
    return dict(web=len(answers.splitlines()),walk=len(walks.splitlines()))

def install(run):
    reset()
    os.environ.update(ACTIVE_BINDINGS=str(D/'publication.rs'), ACTIVE_DIR=str(D))
    run('rustc','--edition=2021','--crate-type=rlib','--crate-name','active_bindings','-O',
        'oracle/adapter/lib.rs','-L',D,'-lstatic=publication','-o',D/'libactive_bindings.rlib')
    (web/'Cargo.toml').write_text((web/'Cargo.toml').read_text().replace('[package]','[package]\nbuild = "active_build.rs"'))
    shutil.copyfile('oracle/adapter/reader.c',D/'reader.c')
    shutil.copyfile('oracle/adapter/cargo.rs',web/'active_build.rs')
    run('rustc','--edition=2021','-O','oracle/adapter/build.rs','-L',D,'-o',D/'active_build')
    run('rustc','--edition=2021',root/'web/build.rs','-o',D/'reference')
    out=D/'reference_out'
    out.mkdir(exist_ok=True)
    os.environ.update(OUT_DIR=str(out),RUSTC=shutil.which('rustc'))
    directives=run(D/'reference',cwd=web)
    original=(out/'reader.wasm').read_bytes()
    (out/'reader.wasm').unlink()
    (out/'libexact_markdown.rlib').unlink()
    assert run(D/'active_build','0',cwd=web)==directives
    assert (out/'reader.wasm').read_bytes()==original
    del os.environ['OUT_DIR']
    (src/'active.rs').write_text(active.adapt((root/'web/src/active.rs').read_text()))
    for name in ['auth.rs','live_replies.rs']:
        p=Path('oracle/adapter')/name
        if p.exists(): shutil.copyfile(p,src/name)

def tests(run,full=False):
    from suites import run_suites
    install(run)
    result=run_suites(D,tree,full,Path("integration.json") if full else D/"focused.json")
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
