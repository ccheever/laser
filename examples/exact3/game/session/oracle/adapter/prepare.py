"""Apply replacements in a private copy. Leave the reference and tests intact."""
from pathlib import Path
import shutil, sys

root, dest = map(Path, sys.argv[1:])
for tree in ['game','gpu','apple','android']:
    shutil.copytree(root/tree,dest/tree,symlinks=True)
shutil.copyfile(root/'rust-toolchain.toml',dest/'rust-toolchain.toml')
src=dest/'game/session/src'
def replace(file,old,new):
    path=src/file
    code=path.read_text()
    assert code.count(old)==1,old
    path.write_text(code.replace(old,new))

def module(name):
    path=src/(name+'.rs')
    code=path.read_text()
    path.write_text(Path('oracle/adapter',name+'.rs').read_text()+'\n'+code[code.index('#[cfg(test)]'):])

replace('lib.rs','mod clock;', 'use session_k::ffi;\nmod clock;')
module('clock')
