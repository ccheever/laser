from pathlib import Path
import re,sys,shutil
sys.path.append(str(Path(__file__).resolve().parents[2]/'oracle'))
from projections import declarations

def join(root, work):
    paths=[root/f for f in (root/'order').read_text().splitlines()]
    latest=max((root/'../../../base/snapshot').glob('[0-9]*'))
    for path in paths:
        if path.parent==root/'vendor/base':
            assert path.read_bytes()==(latest/path.name).read_bytes()
            print('Matched base', latest.name, path.name)
    shutil.copyfile(root/'../types.lsrk',work/'types.lsrk')
    source='\n'.join(declarations(p.resolve(),p.read_text()) for p in paths)
    source=source.replace('from "text.lsrk" import base_validate', '')
    return '\n'.join(re.findall(r'^from .*$',source,re.M))+'\n'+re.sub(r'^from .*$','',source,flags=re.M)
