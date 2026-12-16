"""Build a local Git index for Cargo fixtures that query tracked paths."""
import os, re, shutil, subprocess, sys
from pathlib import Path

filters=['hourly::artifacts::','hourly::artifact_tests::','::cargo_admission::','::tool_paths::']
def prepare(tree,root):
    if not (root/'.git/index').exists():
        if sys.platform=='darwin' and not (tree/'.git').exists() and not root.exists():
            subprocess.run(['cp','-cR',tree,root],check=True)
        else:
            shutil.copytree(tree,root,dirs_exist_ok=True,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
        for args in [['init','-q'],['add','-f','--all']]:
            subprocess.run(['git']+args,cwd=root,check=True)

def command():
    return ['cargo','test','--offline','--locked','-p','exact-loop','--lib','--',*filters,'--include-ignored','--test-threads=1']

def suite(root,work,kind):
    cmd=command()
    log=work/(kind+'.log')
    environment=dict(os.environ,CARGO_TARGET_DIR=str(work/kind))
    if kind=='adapted':
        marker=work/'reached.tsv'
        marker.write_text('')
        environment['ART_REACHED']=str(marker)
    with log.open('w') as f:
        p=subprocess.run(cmd,cwd=root,stdout=f,stderr=subprocess.STDOUT,env=environment)
    s=log.read_text()
    cases=dict(re.findall(r'^test (\S+) \.\.\. (ok|FAILED)$',s,re.M))
    assert len(cases)==51 and 'test result:' in s,s[-2000:]
    assert bool(p.returncode)==('FAILED' in cases.values())
    return dict(command=' '.join(cmd),passed=list(cases.values()).count('ok'),failed=[k for k,v in cases.items() if v!='ok'])

if __name__=='__main__':
    work=Path(os.environ['CARGO_TARGET_DIR'])/'artifacts'
    root=work/'indexed'
    prepare(Path(os.environ['RUST_TREE']),root)
    print(suite(root,work,'stock'))
