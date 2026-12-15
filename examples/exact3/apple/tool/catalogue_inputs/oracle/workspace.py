"""Keep the pin read-only. Cargo tests need a real root for git ls-files."""
import os, shutil, subprocess, sys
from pathlib import Path
work=Path(os.environ["W"])
tree=Path(os.environ["RUST_TREE"]).resolve()
copy=work/"exact3"
tool=copy/"apple/tool"
src=tool/"src/build"
def prepare():
    if copy.exists():
        if not (work/"owned-copy").exists():
            raise RuntimeError("unexpected directory at scratch destination")
        shutil.rmtree(copy)
    if tree==copy or tree in copy.parents:
        raise RuntimeError("scratch inside Rust reference")
    (work/"owned-copy").touch()
    if sys.platform=="darwin" and not (tree/".git").exists() and not (tree/"target").exists():
        subprocess.run(["cp","-cR",tree,copy],check=True)
    else:
        shutil.copytree(tree,copy,symlinks=True,ignore=lambda d,n: {".git","target"} if Path(d)==tree else set())
    subprocess.run(["git","init","-q"],cwd=copy,check=True)
if __name__=="__main__": prepare()

def test(package, name, filters=()):
    args=["cargo","test","--offline","--locked","-p",package,"--lib","--","--test-threads=1",*filters]
    env=os.environ.copy()
    env['AT_CI_VECTORS']=str(work/'actual.jsonl')
    env['TMPDIR']=str(work.parent.parent)
    env['AT_CI_MORE']=str(work/'more.jsonl')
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
    if status or not totals:
        result['failure']=output[-2800:].replace(str(work),'$W')
    print(result,flush=True)
    return result

def harvest():
    path=src/'catalogue_inputs.rs'
    original=(tree/'apple/tool/src/build/catalogue_inputs.rs').read_bytes()
    path.write_bytes(original+Path('oracle/harvest.rs').read_bytes())
    try:
        result=test('exact-apple-tool','harvest',['at_ci_reference','at_ci_more_reference'])
        assert result['exit']==0 and result['passed']==2
        assert (work/'actual.jsonl').read_bytes()==Path('oracle/vectors.jsonl').read_bytes()
        assert (work/'more.jsonl').read_bytes()==Path('oracle/more.jsonl').read_bytes()
        return result
    finally:
        path.write_bytes(original)
