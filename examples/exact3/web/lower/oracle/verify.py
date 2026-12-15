from pathlib import Path
import os
from overlay import prepare


def verify(work,rust,stage,run,mode):
    tree=prepare(work,rust)
    # Recheck every scalar with the pinned Rust compiler. This is a
    # property table committed with the K source, never a build input.
    table=work/'printable'
    run('rustc','--edition=2021','-O',Path('oracle/printable.rs').resolve(),'-o',table,cwd=rust)
    transitions=run(table)
    assert 'const WEB_LOWER_DEBUG: Slice[u8]=b"'+transitions+'"' in Path('witness_check.lsrk').read_text()
    stage['unicode_transitions']=len(transitions)//16
    actual=work/'actual.tsv'
    result=run('cargo','test','--offline','--locked','-p','exact-static-web','--lib',
               'lower_vectors',cwd=tree,env=dict(os.environ,WEB_VECTORS=str(actual)))
    assert 'expr::lower_oracle::lower_vectors ... ok' in result
    vec=Path('oracle/vectors.txt')
    if mode=='harvest': vec.write_bytes(actual.read_bytes())
    assert vec.read_bytes()==actual.read_bytes()
    stage['web_vectors']=len(vec.read_text().splitlines())
    extra=Path('oracle/vectors.extra')
    if mode=='harvest': extra.write_bytes(actual.with_suffix('.extra').read_bytes())
    assert extra.read_bytes()==actual.with_suffix('.extra').read_bytes()
    stage['extra_vectors']=len(extra.read_text().splitlines())
