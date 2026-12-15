from pathlib import Path
import re
from mutations import reachable

def module(n):
    src=Path(n+".lsrk").read_text()
    # Base 004 SHA uses two spaces per level. A joined unit needs
    # one indentation convention across all dependencies.
    src=re.sub(r'(?m)^(?:  )+',lambda m:"\t"*(len(m[0])//2),src)
    # Distinct private helpers share a spelling in base 004.
    return src.replace("base_nibble","base_codec_nibble") if n=="vendor/base/codec" else src

def join(names):
    return '\n'.join(module(n) for n in names)

def library():
    deps=[]
    for group,names in [
        ('grants','types sha256 ucd unicode text paths process presence vocabulary codec sets subsumes json'),
        ('seam','grants'),
        ('plan','types reader bytecode decode layout'),
        ('analysis','common viewport types plan code format media viewport_reads'),
        ('base','fields text radix pull number codec json digest'),
        ('schema','types common symbols node rows rom vocabulary numbers metrics'),
        ('num','records utf8 decimal writer digits text lib'),
        ('svg','types color/types color/named color/decimal color/common color/syntax color/parse text color'),
    ]:
        deps.extend('vendor/'+group+'/'+n for n in names.split())
    vendor=re.sub(r'(?m)^from .* import .*$', '', join(deps)).replace('@export_abi','')
    local=join('schema types lib capabilities uses activation roles writer decorations bridge design head fonts props styles wake theme keyframes layout structure debug paint'.split())
    return reachable(vendor,local)
