"""Check the external inputs and the stock Rust negative control."""
from pathlib import Path as P
import os, json
from run import work
from integrate import suite

def vendor():
    snapshots=P(os.environ.get('CE_BASE_SNAPSHOTS','../../../base/snapshot'))
    versions=sorted(path for path in snapshots.iterdir() if path.name.isdigit())
    assert versions
    matches={}
    for path in sorted(P('vendor/base').rglob('*.lsrk')):
        relative=P(*path.parts[3:])
        copies=[v.name for v in versions if (v/relative).is_file() and (v/relative).read_bytes()==path.read_bytes()]
        print(path,'matches base snapshots',*copies,flush=True)
        assert versions[-1].name in copies
        matches[str(path)]=copies
    assert matches
    root=P(os.environ.get('CE_ENGINE_ROOT','..'))
    for file in sorted(P('vendor/scene').glob('*.lsrk')):
        assert file.read_bytes()==(root/'../../scene'/file.name).read_bytes(),file
    assert P('vendor/engine/pairs.lsrk').read_bytes()==(root/'engine/pairs.lsrk').read_bytes()
    return matches

def bypass(rust,work):
    # Replace every adapter entry with its original Rust implementation by
    # using the unmodified workspace. The tests themselves should still pass.
    checks={}
    for name,selector in [('library',['--lib','--','kept_tests::','publisher::']),
                          ('row_pairs',['--test','row_pairs']),
                          ('ignored_pairs',['--test','row_pairs','--','--ignored'])]:
        checks[name]=suite(rust,work,'bypass_'+name,['-p','exact-core-engine',*selector])
        assert checks[name]['exit']==0 and checks[name]['passed']>0 and checks[name]['bypass_rejected']
    return checks

if __name__=='__main__':
    facts=dict(exact3=os.environ['EXACT3_PIN'],base=vendor(),
               stock=bypass(P(os.environ['RUST_TREE']),P(os.environ['TMPDIR'])))
    (work/'bypass.json').write_text(json.dumps(facts,indent=2)+'\n')
