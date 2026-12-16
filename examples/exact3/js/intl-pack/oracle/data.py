"""Quote K's byte buffers as literals, without interpreting provider data."""
from pathlib import Path
import hashlib, sys

def literal(name):
    data=(Path(sys.argv[1])/(name+'.raw')).read_bytes()
    quote=[chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in range(256)]
    return 'const JP_'+name+': Slice[u8]=b"'+''.join(map(quote.__getitem__,data))+'"\n'

for line in Path(__file__).with_name('layout.sha256').read_text().splitlines():
    digest,filename=line.split()
    assert hashlib.sha256((Path(sys.argv[1])/filename).read_bytes()).hexdigest()==digest,filename
Path('tables.lsrk').write_text(literal('FALLBACK')+literal('LOCALES')+literal('ATTR'))
Path('baked.lsrk').write_text(''.join(literal(d+'_'+f) for d in ('BASE','COLL') for f in ('INDEX','BANK')))
