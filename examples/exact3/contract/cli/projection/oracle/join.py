from pathlib import Path
import shutil
def join(work):
    shutil.copy('../shared.lsrk',work)
    for f in Path('vendor/base').glob('*.lsrk'): shutil.copy(f,work)
    src = 'from "shared.lsrk" import CliStoreRow\nfrom "number.lsrk" import base_display\n'
    for f in ['quote','layouts','tests_json']:
        src+=Path(f+'.lsrk').read_text()+'\n'
    (work/'projection.lsrk').write_text(src)
    return src
if __name__=='__main__':
    import sys
    join(Path(sys.argv[1]))
