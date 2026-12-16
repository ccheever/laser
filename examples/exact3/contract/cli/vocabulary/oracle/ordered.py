"""Optional focused rerun after changing only the delivery of the two command streams."""
from pathlib import Path
import os,sys,shlex,subprocess
from adapter.install import install, adapter
from integration import results

commands=[
    ['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','--test','it','--lib','--bins','--','--test-threads=2','vocab::','docs::','functions::tests::'],
    ['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-agent-mcp','--','--test-threads=2'],
]

def run(base,work,rust):
    tree=base/'tree'
    assert (base/'adapter-selected.log').is_file()
    install(tree,rust,work)
    env=dict(os.environ,TMPDIR=str(base/'fixtures'),CARGO_PROFILE_TEST_DEBUG='0',CARGO_TARGET_DIR=str(tree/'target'),
             VOCAB_WORK=str(work),RUSTC_WRAPPER=str(adapter/'compiler.py'),
             RUSTDOCFLAGS='-L dependency='+str(work)+' --extern vocab_turn='+str(work/'libvocab_turn.rlib')+' --extern vocab_k='+str(work/'libvocab_k.rlib'))
    env.pop('EXACT_ROOT',None)
    for i,cmd in enumerate(commands):
        with (base/f'ordered-{i}.log').open('w') as log:
            status=subprocess.run(cmd,cwd=tree,env=env,stdout=log,stderr=subprocess.STDOUT).returncode
        (base/f'ordered-{i}.exit').write_text(str(status))

def collect(base):
    rows=[]
    for i,cmd in enumerate(commands):
        log=(base/f'ordered-{i}.log').read_text(errors='replace')
        rows.append(dict(command=shlex.join(cmd),exit=int((base/f'ordered-{i}.exit').read_text()),cases=results(log)))
    return rows

if __name__=='__main__':
    run(Path(sys.argv[1]).resolve(),Path(os.environ['CARGO_TARGET_DIR']).resolve()/'vocabulary',Path(os.environ['RUST_TREE']).resolve())
