"""Select the exact definitions used by game/data from the vendored K snapshots."""
from pathlib import Path
import re
for path,names in [('base/text', ['base_find','base_scalar','base_validate']),
                   ('base/number',['base_digits']),('data/types',['GDSip'])]:
    src=Path('vendor',path+'.lsrk').read_text()
    for name in names:
        m=re.search(r'^(?:@export_abi\n)?(?:pub fn |record )'+name+r'\b[^\n]*\n(?:\t[^\n]*\n)+',src,re.M)
        assert m, name
        print(m[0])
