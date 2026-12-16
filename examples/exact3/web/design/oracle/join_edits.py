import os, subprocess, shutil, sys
from stage import root,work,stage,shared_json
from forma import assembly
from witness import instrument
def edits(extended=False):
    f=root.parent/'edits'
    subprocess.run([sys.executable,'-B',f/'oracle/join.py',work/'editdep.lsrk'],check=True)
    with (work/'editdep.lsrk').open('a') as out:
        # Edits already supplies the identical text, fields, number and radix.
        for source in shared_json():
            if source.stem=='radix': continue
            for line in source.read_text().splitlines():
                if not line.startswith('from '): out.write(line.expandtabs(2)+'\n')
        if extended: out.write(assembly())
        # The broad driver uses exactly the first five design modules.
        # Projection and the streaming table are exercised on the extended link.
        exclude=('storage.lsrk',) if extended else ('errors.lsrk','sources.lsrk','verdict.lsrk','lookup.lsrk','storage.lsrk')
        for line in stage((*exclude,'imports.lsrk','styles.lsrk')).splitlines():
            if not line.startswith('from '):
                out.write(line.expandtabs(2)+'\n')
    subprocess.run([os.environ['LASER'],'build','editdep.lsrk','--release','--lean','--emit-abi','editsabi','--static-lib','libeditdep.a'],cwd=work,check=True,stdout=(work/'editdep.log').open('w'))
    if not extended:
        shutil.copyfile(work/'editdep.log',work/'broad.log')
    if extended:
        (work/'next').mkdir(exist_ok=True)
        shutil.copyfile(work/'editdep.log',work/'next/editdep.log')
    subprocess.run(['rustc','--edition=2021','--crate-name','linked_design','--crate-type=rlib','-O',instrument('editsabi/editdep.rs'),'-L','.','-l','static=editdep','-o','liblinked_design.rlib'],cwd=work,check=True)
if __name__=='__main__': edits()
