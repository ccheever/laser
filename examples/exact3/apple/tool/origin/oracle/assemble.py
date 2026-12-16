from pathlib import Path
import re,sys,shutil
sys.path.append(str(Path(__file__).resolve().parents[2]/'oracle'))
from projections import declarations

def join(root, work, support=False):
    paths=[root/f for f in (root/'order').read_text().splitlines()]
    if support:paths=[p for p in paths if p.name!="fragments.lsrk"]
    snapshot=max((p for p in (root/'../../../base/snapshot').iterdir() if p.name.isdecimal()),key=lambda p:int(p.name))
    for path in paths:
        if path.parent==root/'vendor/base':
            assert path.read_bytes()==(snapshot/path.name).read_bytes()
            print('Matched base', snapshot.name, path.name)
    shutil.copyfile(root/'../types.lsrk',work/'types.lsrk')
    source='\n'.join(declarations(p.resolve(),p.read_text()) for p in paths)
    source=source.replace('from "text.lsrk" import base_validate', '')
    return '\n'.join(re.findall(r'^from .*$',source,re.M))+'\n'+re.sub(r'^from .*$','',source,flags=re.M)+catalogue(root)

def catalogue(root):
    from projections import selected
    folder=root.parent/'catalogue_inputs'
    return ('\n'+selected((folder/'recipe.lsrk').read_text(),'at_ci_equal at_ci_prefix')
            +'\n@export_abi\n'+selected((folder/'archive.lsrk').read_text(),'at_catalogue_flags'))
