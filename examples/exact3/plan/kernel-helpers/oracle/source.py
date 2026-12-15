from pathlib import Path
import re
from mutations import reachable

def join(names):
    return '\n'.join(Path(n+'.lsrk').read_text() for n in names)

def library():
    deps=[]
    for group,names in [
        ('grants','types sha256 text paths process presence vocabulary codec sets subsumes json'),
        ('base','text number codec json digest'),
        ('schema','types common symbols'),
        ('num','utf8 decimal writer digits text'),
        ('svg','types color/named color/decimal color/common color/syntax color/parse text color'),
    ]:
        deps.extend('vendor/'+group+'/'+n for n in names.split())
    vendor=re.sub(r'(?m)^from .* import .*$', '', join(deps)).replace('@export_abi','')
    local=join('schema types seam lib capabilities uses activation roles writer decorations bridge design'.split())
    return reachable(vendor,local)
