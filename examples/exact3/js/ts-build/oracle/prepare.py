from pathlib import Path
import shutil

def sources(d):
    for f in [*Path('vendor/base/007').glob('*.lsrk'), *Path('.').glob('*.lsrk')]:
        shutil.copy(f,d/f.name)
    order='records report unicode text words tokens number lex analysis output context policy lib'.split()
    joined=Path('vendor/base/007/text.lsrk').read_text().expandtabs(2)+'\n'
    joined+='\n'.join((Path('vendor/admit')/(name+'.lsrk')).read_text() for name in order)
    (d/'admit.lsrk').write_text(joined)
