from pathlib import Path
import re
def join():
    parts=[]
    for name in Path('modules').read_text().split():
        s=Path(name+'.lsrk').read_text()
        if name == 'vendor/game/host/bytes':
            # Link the local base_compare implementation of gh_eq instead.
            s, count = re.subn(r'^fn gh_eq\(.*(?:\n\t.*)*\n', '', s, flags=re.M)
            assert count == 1
        if name.startswith('vendor/'):
            s=re.sub('^(?:from .* import .*|@export_abi)$','',s,flags=re.M)
            s=re.sub('^pub fn ','fn ',s,flags=re.M)
        parts.append(s)
    return '\n'.join(parts)
if __name__=='__main__': print(join())
