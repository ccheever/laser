from pathlib import Path
import os
from overlay import prepare


def verify(work,rust,stage,run,mode):
    tree=prepare(work,rust)
    actual=work/'actual.tsv'
    result=run('cargo','test','--offline','--locked','-p','exact-static-web','--lib',
               'lower_vectors',cwd=tree,env=dict(os.environ,WEB_VECTORS=str(actual)))
    assert 'expr::lower_oracle::lower_vectors ... ok' in result
    vec=Path('oracle/vectors.txt')
    if mode=='harvest': vec.write_bytes(actual.read_bytes())
    assert vec.read_bytes()==actual.read_bytes()
    stage['web_vectors']=len(vec.read_text().splitlines())
