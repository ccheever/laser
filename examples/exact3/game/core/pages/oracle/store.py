from pathlib import Path
import os,subprocess,sys
g=Path(sys.argv[1]).resolve()
from join_sources import source
from parity import test
s=source(g,store=True)
base=s
def literal(data):
    if data=='-': return 'b""'
    return 'b"'+''.join(f'\\x{x:02x}' for x in bytes.fromhex(data))+'"'
for i,line in enumerate(Path('store.txt').read_text().splitlines()):
    op,a,b,*ans=line.split()
    s+=f'pub fn test_gc_pages_store_{i}() -> bool:\n\treturn '
    if op=='diff':
        s+=f'gc_pages_vector_diff(a: {literal(a)}, b: {literal(b)})=={ans[0]}\n'
    else:
        s+=f'gc_pages_shown(src: {literal(a)}, expected: {literal(b)})\n'
vectors=s[len(base):]
if '--vectors' in sys.argv:
    print(vectors,end='')
    sys.exit(0)
assert vectors==(g/'oracle/store_vectors.lsrk').read_text()
s+=(g/'oracle/store_limits.lsrk').read_text()
if '--source' in sys.argv:
    print(s)
    sys.exit(0)
prefix=base[:-len((g/'oracle/store.lsrk').read_text())]
body=s[len(prefix):]
for name,body in [('store',body),('length',body.replace('if a.len!=b.len: return n','if a.len!=b.len: return 0')),
                  ('decimal',body.replace('dst[n]=46','dst[n]=44'))]:
    file=Path('fixture_'+name+'.lsrk')
    file.write_text(prefix+body)
    if name=='store':
        test(file)
        subprocess.run([os.environ['LASER'],'verify',file,'--lean','--json'],stdout=open('fixture.json','w'),check=True)
    else:
        test(file,'store_')
        print('refused',name)
