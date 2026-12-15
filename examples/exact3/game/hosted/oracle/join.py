from pathlib import Path
import re
def join():
    parts=[]
    for name in Path('modules').read_text().split():
        s=Path(name+'.lsrk').read_text()
        if name.startswith('vendor/'):
            s=re.sub('^(?:from .* import .*|@export_abi)$','',s,flags=re.M)
            s=re.sub('^pub fn ','fn ',s,flags=re.M)
        parts.append(s)
    return '\n'.join(parts)
if __name__=='__main__': print(join())
