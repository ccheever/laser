import os, shutil, subprocess, re
from pathlib import Path

def prepare(tree,source):
    if tree.exists():
        raise FileExistsError(tree)
    shutil.copytree(source,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    root=tree/'session/src'
    fixture=(root/'state_tests/compiled_argument_tests.rs').read_text().split('fn a_held_selection_edits_the_addressed_call()')[1].split('r#"')[1].split('"#;')[0]
    (root/'selection_fixture.contract').write_text(fixture)
    for rel,probe in [('selection.rs','history'),('state_tests.rs','stock')]:
        p=root/rel
        with p.open('a') as f:
            f.write('\n#[cfg(test)]\nmod selection_probe {\nuse super::*;\n'+Path('oracle/'+probe+'.rs').read_text()+'\n}\n')

def probe(tree,work,run):
    env=dict(os.environ,SES_HISTORY=str(work/'history.jsonl'),SES_STATE=str(work/'state.jsonl'))
    out=run('cargo','test','--offline','--locked','-p','exact-session','--lib','selection_oracle_','--','--test-threads=1',cwd=tree,env=env)
    assert '2 passed; 0 failed' in out,out

if __name__=='__main__':
    target=Path(os.environ['CARGO_TARGET_DIR'])
    tree=target/'pick_rust'
    prepare(tree,Path(os.environ['RUST_TREE']))
    def run(*cmd,**kw):
        res=subprocess.run(cmd,stdout=subprocess.PIPE,text=True,**kw)
        print(res.stdout)
        res.check_returncode()
        return res.stdout
    probe(tree,target,run)
