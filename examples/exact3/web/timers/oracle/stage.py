import os, shutil
from pathlib import Path

def prepare(work, name):
    tree=work/name
    if not tree.exists():
        shutil.copytree(os.environ['RUST_TREE'],tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    src=tree/'web/src'
    orig=Path(os.environ['RUST_TREE'])/'web/src'
    shutil.copyfile('oracle/adapter/inputs.rs',src/'timer_inputs.rs')
    lib=(orig/'lib.rs').read_text()+'\nmod timer_inputs;\n'
    if name=='reference':
        shutil.copyfile('oracle/harvest.rs',src/'timer_oracle.rs')
        lib+='#[cfg(test)] mod timer_oracle;\n'
        (src/'clock.rs').write_text((orig/'clock.rs').read_text()+'\n#[cfg(test)] pub(crate) fn oracle_interval(s:&str)->Result<String,String>{interval(s)}\n')
    (src/'lib.rs').write_text(lib)
    return tree

def oracle(work,run):
    tree=prepare(work,'reference')
    path=work/'answers.tsv'
    run('cargo','test','--offline','--locked','--manifest-path',tree/'Cargo.toml','-p','exact-static-web','--lib',
        '--','--exact','timer_oracle::harvest',env=dict(os.environ,VECTORS=str(path)))
    return path.read_text()
