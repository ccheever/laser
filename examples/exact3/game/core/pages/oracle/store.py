from pathlib import Path
import os,subprocess,sys
g=Path(sys.argv[1]).resolve()
data=Path(os.environ.get('PAGES_DATA',g.parent/'vendor/game/data'))
s=(data/'text.lsrk').read_text()+(g/'oracle/store.lsrk').read_text()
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
for name,body in [('store',s),('length',s.replace('if a.len!=b.len: return n','if a.len!=b.len: return 0')),
                  ('decimal',s.replace('dst[n]=46','dst[n]=44'))]:
    file=Path('fixture_'+name+'.lsrk')
    file.write_text(body)
    r=subprocess.run([os.environ['LASER'],'test',file],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    if name=='store':
        print(r.stdout)
        r.check_returncode()
        subprocess.run([os.environ['LASER'],'verify',file,'--lean','--json'],stdout=open('fixture.json','w'),check=True)
    else:
        assert r.returncode and 'FAIL test_gc_pages_store_' in r.stdout,r.stdout
        print('refused',name)
