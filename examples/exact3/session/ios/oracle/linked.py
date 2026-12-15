from workspace import tree,work,workspace,crate,config,copy
from pathlib import Path
import os,shutil,subprocess

def prepare(fresh=True):
    if (crate/'build.rs').exists():
        (crate/'build.rs').unlink()
    if fresh: copy()
    ex=crate/'examples'
    ex.mkdir(exist_ok=True)
    folder=ex/'ios_vectors'
    folder.mkdir(exist_ok=True)
    code=(crate/'src/lib.rs').read_text()
    for part in ['pool','carrier','replay','edit','design']:
        extra=Path(f'oracle/{part}.rs')
        (folder/(part+'.rs')).write_text((crate/f'src/{part}.rs').read_text()+'\n'+(extra.read_text() if extra.exists() else ''))
    (folder/'main.rs').write_text(code+'\n'+Path('oracle/linked.rs').read_text())
    return ['cargo','run',*config,'-q','-p','exact-session-ios','--example','ios_vectors']

if __name__=='__main__':
    args=prepare()
    subprocess.run(args,cwd=workspace,check=True,stdout=open(work/'linked.txt','w'))
