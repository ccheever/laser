from pathlib import Path
import os, shutil, subprocess
tree=Path(os.environ['RUST_TREE']).resolve()
target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
work=target/'ios-check'
workspace=work/'workspace'
crate=workspace/'session/ios'
config=['--offline','--locked','--config','profile.dev.package."*".opt-level=0','--config','profile.dev.debug=0']
def copy():
    def omit(folder,names):
        return {n for n in names if n in ('.git','target') or Path(folder,n)==target}
    work.mkdir(exist_ok=True,parents=True)
    shutil.copytree(tree,workspace,dirs_exist_ok=True,ignore=omit)
    # exact-apple-tool enumerates source inputs with git ls-files, including
    # untracked files. Use a private index with no remotes or history.
    subprocess.run(["git","init","-q",workspace],check=True)
if __name__=='__main__':
    copy()
    subprocess.run(['cargo','build',*config,'-p','exact-session-ios','--lib','--message-format=json'],stdout=open(work/'cargo.jsonl','w'),cwd=workspace,check=True)
