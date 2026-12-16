from pathlib import Path
import os,subprocess,shutil
def indexed(tree,dest):
    if not (dest/'.git').is_dir():
        shutil.copytree(tree,dest,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
        subprocess.run(['git','init','-q'],cwd=dest,check=True)
        subprocess.run(['git','add','--force','--all'],cwd=dest,check=True)
    else:
        shutil.rmtree(dest/'loop')
        shutil.copytree(tree/'loop',dest/'loop',symlinks=True)
if __name__=='__main__':
    indexed(Path(os.environ['RUST_TREE']),Path(os.environ['CARGO_TARGET_DIR'])/'dispatch'/'integrated')
