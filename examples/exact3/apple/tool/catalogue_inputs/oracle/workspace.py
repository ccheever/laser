"""Keep the pin read-only. Cargo tests need a real root for git ls-files."""
import os, shutil, subprocess, sys
from pathlib import Path
work=Path(os.environ["W"])
tree=Path(os.environ["RUST_TREE"]).resolve()
copy=work/"exact3"
tool=copy/"apple/tool"
src=tool/"src/build"
def prepare():
    if tree==copy.resolve() or tree in copy.resolve().parents or copy.resolve() in tree.parents:
        raise RuntimeError("scratch overlaps the Rust reference")
    if copy.exists():
        if not (work/"owned-copy").exists():
            raise RuntimeError("unexpected directory at scratch destination")
        # Cargo fingerprints track the disposable tree. Keep only its
        # compiled dependency cache, never source or test observations.
        debug=copy/"target/debug"
        if debug.is_dir() and not debug.is_symlink() and not (work/"warm-debug").exists():
            debug.rename(work/"warm-debug")
        shutil.rmtree(copy)
    (work/"owned-copy").touch()
    if sys.platform=="darwin" and not (tree/".git").exists() and not (tree/"target").exists():
        subprocess.run(["cp","-cR",tree,copy],check=True)
    else:
        shutil.copytree(tree,copy,symlinks=True,ignore=lambda d,n: {".git","target"} if Path(d)==tree else set())
    if (work/"warm-debug").is_dir():
        (copy/"target").mkdir(exist_ok=True)
        (work/"warm-debug").rename(copy/"target/debug")
    subprocess.run(["git","init","-q"],cwd=copy,check=True)
if __name__=="__main__": prepare()

def test(package, name, filters=()):
    args=["cargo","test","--offline","--locked","-p",package,"--lib","--","--test-threads=1",*filters]
    env=os.environ.copy()
    env['AT_CI_VECTORS']=str(work/'actual.jsonl')
    env['TMPDIR']=str(work.parent.parent)
    env['AT_CI_MORE']=str(work/'more.jsonl')
    env['AT_CI_SCOPE']=str(work/'scope.jsonl')
    env['AT_CI_STREAM']=str(work/'stream-out.tsv')
    env['AT_CI_CONFIG']=str(work/'config.jsonl')
    env.pop("SDKROOT",None)
    env.setdefault('CARGO_HOME',str(Path.home()/'.cargo'))
    env.setdefault('RUSTUP_HOME',str(Path.home()/'.rustup'))
    env['HOME']=str(work/'home')
    Path(env['HOME']).mkdir(exist_ok=True)
    env['CLANG_MODULE_CACHE_PATH']=str(work/'clang')
    env['SWIFT_MODULECACHE_PATH']=str(work/'swift')
    log=work/(name+'.log')
    with log.open('w') as out:
        status=subprocess.run(args,cwd=copy,env=env,stdout=out,stderr=subprocess.STDOUT).returncode
    import re
    output=log.read_text(errors='replace')
    totals=re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out",output)
    result=dict(command=" ".join(args),exit=status)
    if totals:
        result.update(zip(('passed','failed','ignored','measured','filtered'),map(int,totals[-1])))
    result['failed_tests']=[]
    if totals and result['failed']:
        summary=output.rsplit('\nfailures:\n',1)[-1].split('\ntest result:',1)[0]
        result['failed_tests']=sorted(line.strip() for line in summary.splitlines() if line.startswith('    '))
    if status or not totals:
        result['failure']=output[-2800:].replace(str(work),'$W')
    print(result,flush=True)
    return result

def harvest():
    path=src/'catalogue_inputs.rs'
    original=(tree/'apple/tool/src/build/catalogue_inputs.rs').read_bytes()
    path.write_bytes(original+Path('oracle/harvest.rs').read_bytes()+Path('oracle/stream.rs').read_bytes())
    try:
        result=test('exact-apple-tool','harvest',['at_ci_reference','at_ci_more_reference','at_ci_scope_reference','at_ci_config_reference','at_ci_stream_reference'])
        assert result['exit']==0 and result['passed']==5
        assert (work/'stream-out.tsv').read_bytes()==Path('oracle/stream.tsv').read_bytes()
        assert (work/'actual.jsonl').read_bytes()==Path('oracle/vectors.jsonl').read_bytes()
        assert (work/'more.jsonl').read_bytes()==Path('oracle/more.jsonl').read_bytes()
        assert (work/'scope.jsonl').read_bytes()==Path('oracle/scope.jsonl').read_bytes()
        assert (work/'config.jsonl').read_bytes()==Path('oracle/config.jsonl').read_bytes()
        return result
    finally:
        path.write_bytes(original)

def restore_tool():
    # Reuse dependencies in the private checkout after an adapter run.
    # Every modified Rust file belongs to the overlay. Verify the checkout
    # marker before replacing any of them.
    if not (work/'owned-copy').is_file() or copy.resolve()==tree:
        raise RuntimeError("disposable checkout only")
    for name in ['catalogue','catalogue_recipe_runner','catalogue_recipe','catalogue_inputs','archive_recipes']:
        dest=src/(name+'.rs')
        shutil.copyfile(tree/dest.relative_to(copy),dest)
    shutil.copyfile(tree/'apple/tool/src/lib.rs',tool/'src/lib.rs')
    for p in [tool/'src/at_ci.rs',tool/'build.rs']:
        assert not (tree/p.relative_to(copy)).exists()
        if p.exists(): p.unlink()

def complete(row):
    return (row.get('passed',0)>0 and row['failed']==len(row['failed_tests'])
            and row['exit']==(101 if row['failed'] else 0))

def same_results(stock,linked):
    return complete(stock) and complete(linked) and all(stock[k]==linked[k] for k in
        ('failed_tests','passed','ignored','failed','filtered','measured','command'))
