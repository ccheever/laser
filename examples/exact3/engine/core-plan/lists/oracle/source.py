from project import select
from pathlib import Path
import re, os

def source(margin=False):
    schema=Path(os.environ.get('CP_SCHEMA','../types.lsrk')).read_text()
    base=Path('vendor/base/006')
    reader=(base/'number.lsrk').read_text().split('@export_abi')[0]
    code=[schema,(base/'fields.lsrk').read_text(),reader,select(base/'number.lsrk','base_integer'),select(base/'text.lsrk','base_scalar','base_validate'),select('vendor/num/records.lsrk','NumPoints')]
    if margin: code=code[:3]
    code.extend((select('vendor/num/lib.lsrk','num_is_css_number') if f=='vendor/geometry.lsrk' else '')+Path(f).read_text() for f in (['margin.lsrk'] if margin else Path('join.txt').read_text().splitlines()))
    return re.sub('^from .*\n','','\n'.join(code),flags=re.M)+'\n'

if __name__=='__main__':
    print(source())
