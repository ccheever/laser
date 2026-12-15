from pathlib import Path
import re
from mutations import reachable

def module(n):
    src=Path(n+".lsrk").read_text()
    # Distinct private helpers share a spelling in base 003.
    return src.replace("base_nibble","base_codec_nibble") if n=="vendor/base/codec" else src

def join(names):
    return '\n'.join(module(n) for n in names)

def library():
    deps=[]
    for group,names in [
        ('grants','types sha256 text paths process presence vocabulary codec sets subsumes json'),
        ('seam','grants'),
        ('analysis','common viewport'),
        ('base','fields text radix number codec json digest'),
        ('schema','types common symbols node'),
        ('num','records utf8 decimal writer digits text lib'),
        ('svg','types color/named color/decimal color/common color/syntax color/parse text color'),
    ]:
        deps.extend('vendor/'+group+'/'+n for n in names.split())
    vendor=re.sub(r'(?m)^from .* import .*$', '', join(deps)).replace('@export_abi','')
    local=join('schema types lib capabilities uses activation roles writer decorations bridge design head fonts ordinals props styles wake theme keyframes layout structure debug paint'.split())
    return reachable(vendor,local)
