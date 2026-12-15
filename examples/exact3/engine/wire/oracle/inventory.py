"""Index a private copy of the archive, never the caller's Git directory."""
import os,shutil,subprocess,sys
from pathlib import Path
dest=Path(sys.argv[1])
root=Path(os.environ["RUST_TREE"]).resolve()
def ignore(src,names):
    return {".git","target"} if Path(src)==root else {".git"}
shutil.copytree(root,dest,dirs_exist_ok=True,ignore=ignore,symlinks=True)
subprocess.run(["git","init","-q",dest],check=True)
subprocess.run(["git","-C",dest,"add","-f","--","."],check=True)
