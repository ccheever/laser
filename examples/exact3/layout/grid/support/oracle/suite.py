"""Exercise the actual private cold grid helpers in an isolated crate copy."""
import hashlib, json, os, shutil, sys
from pathlib import Path
sys.path.insert(0,str(Path('oracle').resolve()))
import check,groups
from check import evidence, laser, root, run, rust, work
from replay import literal
group=Path('support')
oracle=group/'oracle'
vectors=oracle/'vectors.tsv'

def harvest():
    flags=check.harness()
    src=work/'src'
    shutil.copytree(rust/'layout/grid/src',src)
    with (src/'lib.rs').open('a') as out:
        out.write('\nfn main(){ simple_inline::support::harvest_support(); }\n')
    with (src/'simple_inline/support.rs').open('a') as out:
        for path in ['adapter/inputs.rs','harvest.rs']:
            out.write('\n'+(oracle/path).read_text())
    exe=work/'harvest'
    run('rustc',src/'lib.rs',*flags,'-o',exe,cwd=rust)
    raw=run(exe)
    vectors.write_text(raw)
    print('Support rows',len(raw.splitlines()),flush=True)
    return raw.splitlines()

if __name__=='__main__' and sys.argv[1:]==['harvest']:
    harvest()
