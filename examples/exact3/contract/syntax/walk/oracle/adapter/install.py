from pathlib import Path
from project import project
import os,shutil
here=Path(__file__).parent
root=Path(os.environ['RUST_TREE'])
if not Path('work').exists():
    shutil.copytree(root,'work',symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
src=Path('work/contract/syntax/src')
orig=root/'contract/syntax/src'
walk=(orig/'walk.rs').read_text()
header='#![allow(dead_code,unused_variables,missing_docs)]\n'
(src/'walk.rs').write_text(header+project()+'\n'+(here/'walk.rs').read_text()+'\n'+walk[walk.index('#[cfg(test)]'):])
