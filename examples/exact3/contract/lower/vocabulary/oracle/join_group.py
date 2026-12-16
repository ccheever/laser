from pathlib import Path
import sys
import shutil

here = Path(__file__).resolve().parents[1]
root = here.parent
sys.path.insert(0,str(root/'oracle'))
from join import library, joined, import_records

def assemble(work):
    shutil.copyfile(root/'types.lsrk',work/'types.lsrk')
    chunks=[library(syntax=True)]
    for group in [root/'tags',here]:
        chunks.extend(joined(group/path).expandtabs(2) for path in
                      (group/'sources.txt').read_text().splitlines())
    from motion import provider
    base='\n'.join(chunks)
    return import_records(base+'\n'+provider(here,base))

if __name__=='__main__':
    work=Path(sys.argv[1])
    (work/'joined.lsrk').write_text(assemble(work))
