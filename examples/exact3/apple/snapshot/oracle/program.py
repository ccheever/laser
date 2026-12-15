"""Join private provider declarations in their supplying order."""
from pathlib import Path
import re

def source():
    def read(name): return Path(name+'.lsrk').read_text()
    def selected(name,names):
        parts=re.split(r'(?=^(?:pub )?fn )',read(name),flags=re.M)
        return '\n'.join(next(p for p in parts if re.match(r'(?:pub )?fn '+n+r'\b',p)) for n in names.split())
    provider='vendor/scene/'
    parts=[selected('vendor/base/text','base_scalar base_validate'),
           read(provider+'types'),selected(provider+'reorder_payload','scene_utf8'),
           selected(provider+'revision','scene_table_bit'),
           *[read(provider+name) for name in ('bytes','read','sides','snapshot')]]
    return '\n'.join(p.replace('@export_abi\n','') for p in parts)+'\n'+read(provider+'pixel_grid')+'\n'+'\n'.join(
        read(f) for f in ('admission','forest','geometry','observation'))

def verify_providers():
    scene=Path('../../scene')
    base=sorted(Path('../../base/snapshot').glob('[0-9][0-9][0-9]'))[-1]
    for file in Path('vendor').glob('*/*'):
        upstream=base if file.parent.name=='base' else scene
        assert file.read_bytes()==(upstream/file.name).read_bytes(),file
    return base.name
