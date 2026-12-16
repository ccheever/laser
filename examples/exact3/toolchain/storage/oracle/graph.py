"""Use the lead's ordered graph. Stage published siblings in the build tree."""
from pathlib import Path
import shutil
import sys

sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'oracle'))
import source

def assemble(root, work, selected=None):
    body = source.assemble(root,work,selected)
    imports = (root/'storage/imports.lsrk').read_text()
    for file in [root/'shared/lease.lsrk',root/'shared/paths/paths.lsrk',
                 root/'shared/parent/xtc_parent.lsrk',root/'shared/complete/xtc_complete.lsrk',
                 root/'shared/index/xtc_index.lsrk']:
        if '"'+file.name+'"' in imports or '"'+file.name+'"' in body:
            shutil.copyfile(file,work/file.name)
    code = imports+body
    (work/'xtc.lsrk').write_text(code)
    return code

if __name__=='__main__':
    target = Path(sys.argv[1])
    target.mkdir(exist_ok=True,parents=True)
    assemble(Path.cwd(),target)
