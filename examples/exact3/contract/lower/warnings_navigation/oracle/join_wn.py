from pathlib import Path
import sys, shutil, os
root=Path(__file__).resolve().parents[1]
lower=Path(os.environ.get('WN_LOWER',root.parent))
sys.path.insert(0,str(lower/'oracle'))
import join
def library():
    body=join.library(syntax=True)+'\n'
    for f in (root/'sources.txt').read_text().splitlines():
        body+=join.joined(root/f).expandtabs(2)+'\n'
    return join.import_records(body)
if __name__=='__main__':
    shutil.copy(lower/'types.lsrk', Path.cwd())
    Path('nav.lsrk').write_text(library())
