import os, subprocess, shutil, sys
from stage import root,work,stage
from forma import assembly
def edits():
    f=root.parent/'edits'
    subprocess.run([sys.executable,'-B',f/'oracle/join.py',work/'editdep.lsrk'],check=True)
    with (work/'editdep.lsrk').open('a') as out:
        out.write(assembly())
        for line in stage().splitlines():
            if not line.startswith('from '):
                out.write(line.expandtabs(2)+'\n')
    subprocess.run([os.environ['LASER'],'build','editdep.lsrk','--release','--lean','--emit-abi','editsabi','--static-lib','libeditdep.a'],cwd=work,check=True,stdout=(work/'editdep.log').open('w'))
    subprocess.run(['rustc','--edition=2021','--crate-name','linked_design','--crate-type=rlib','-O','editsabi/editdep.rs','-L','.','-l','static=editdep','-o','liblinked_design.rlib'],cwd=work,check=True)
if __name__=='__main__': edits()
