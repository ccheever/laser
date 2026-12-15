"""Run every optional writer test in its own scratch workspace and target."""
import os, re, shutil, subprocess
from stock import P,base,tree
from adapter.install import install

cmd='cargo test --locked --offline --release -p exact-partition-writer --lib -- --ignored --test-threads=2'

def sweep():
    overlay=base/'reference'
    rel=P('engine/partition-writer')
    if not overlay.exists():
        shutil.copytree(tree,overlay,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    shutil.copytree(tree/rel,overlay/rel,dirs_exist_ok=True)
    install(overlay/rel)
    for f in (tree/rel).rglob('*.rs'):
        if f.name.endswith('tests.rs') or f.parent.name=='tests':
            assert f.read_bytes()==(overlay/f.relative_to(tree)).read_bytes()
    log=base/'extended.log'
    # Cargo can replace the other binary while a cwd probe re-executes it.
    env=dict(os.environ,PW_BUILD=str(base),CARGO_TARGET_DIR=str(base/'extended-target'))
    with log.open('w') as stream:
        status=subprocess.call(cmd.split(),cwd=overlay,env=env,stdout=stream,stderr=subprocess.STDOUT)
    output=log.read_text()
    if status:
        print(output[-4000:])
        raise RuntimeError(log)
    n,filtered=map(int,re.findall(r'test result: ok\. (\d+) passed; 0 failed; 0 ignored; 0 measured; (\d+) filtered out;',output)[-1])
    assert n>0
    return n,filtered
