import os,shutil,subprocess
from pathlib import Path

def copyif(src,dst):
    if not dst.exists() or src.read_bytes()!=dst.read_bytes():
        dst.parent.mkdir(exist_ok=True,parents=True)
        shutil.copyfile(src,dst)

def workspace(rust,tmp):
    tree=tmp/'workspace'
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target','.lake'))
    package=Path('engine/core-engine')
    for name in ['Cargo.lock',package/'Cargo.toml',package/'src/lib.rs',*[package/'src'/f'{f}.rs' for f in ['journal','refusal','state','clock_arm']], 'engine/core-link/tests/fixtures/body.expr']:
        copyif(rust/name,tree/name)
    return tree

def harvest(rust,tmp):
    tree=workspace(rust,tmp/"reference")
    src=tree/'engine/core-engine/src'
    manifest=src.parent/"Cargo.toml"
    manifest.write_text(manifest.read_text().replace("[dev-dependencies]", '[dev-dependencies]\nlibm = "=0.2.16"'))
    copyif(Path('oracle/harvest.rs'),src/'state_oracle.rs')
    copyif(Path('oracle/adapter/values.rs'),src/'state_oracle/values.rs')
    copyif(Path("oracle/adapter/fault.rs"),src/"state_oracle/fault.rs")
    with (src/'lib.rs').open('a') as f: f.write('\n#[cfg(test)] mod state_oracle;\n')
    os.environ['CE_VECTORS']=str(tmp/'vectors.tsv')
    cmd=['cargo','test','--offline','--locked','-p','exact-core-engine','--lib','state_oracle::state_vectors']
    (tmp/"vectors.tsv").unlink(missing_ok=True)
    with (tmp/'harvest.log').open('w') as log:
        subprocess.run(cmd,cwd=tree,stdout=log,stderr=subprocess.STDOUT,check=True)
    assert "1 passed; 0 failed" in (tmp/"harvest.log").read_text()
    return (tmp/'vectors.tsv').read_text()

