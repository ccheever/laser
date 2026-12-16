from pathlib import Path
import os, shutil, subprocess, sys
def prepare(tree,root):
    if not root.exists():
        shutil.copytree(tree,root,symlinks=True,ignore=lambda p,names: ['.git','target'] if Path(p)==tree else [])
        (root/'.cli-scratch-copy').touch()
    assert (root/'.cli-scratch-copy').is_file()
    for folder in ['contract/cli/src','contract/syntax/src','contract/types/src','kernel/style/src','engine/core-engine/src','engine/core-plan/src']:
        shutil.rmtree(root/folder)
        shutil.copytree(tree/folder,root/folder,copy_function=shutil.copy)
if __name__=='__main__':
    prepare(Path(os.environ['RUST_TREE']),Path(os.environ['CARGO_TARGET_DIR'])/'runtime-cases/tree')
