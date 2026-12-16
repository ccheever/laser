"""Check runtime ABI coverage on a separate stock probe before the full suites."""
from adapter.install import install,reset
from pathlib import Path
import subprocess,os,shutil
from stock import probe


def linked(tree,work,target,run):
    source=Path(os.environ['RUST_TREE'])
    reset(tree,source)
    install(tree,work)
    root=tree/'session/src'
    for rel,name in [('selection.rs','history'),('state_tests.rs','stock')]:
        with (root/rel).open('a') as f:
            f.write('\n#[cfg(test)]\nmod selection_probe {\nuse super::*;\n'+Path('oracle/'+name+'.rs').read_text()+'\n}\n')
    dest=work/'native'
    dest.mkdir(exist_ok=True)
    probe(tree,dest,run)
    for name in ('history.jsonl','state.jsonl'):
        assert (dest/name).read_bytes()==(target/name).read_bytes(),name
    print('Rust test probes match on the native K adapter',flush=True)


if __name__=='__main__':
    target=Path(os.environ['CARGO_TARGET_DIR'])
    tree=target/'pick_rust'
    def run(*cmd,**kw):
        p=subprocess.run(cmd,stdout=subprocess.PIPE,text=True,**kw)
        print(p.stdout,flush=True)
        p.check_returncode()
        return p.stdout
    linked(tree,target/'selection-library',target,run)
