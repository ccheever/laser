"""Require a successful Lean build and an actual result mismatch on a real vector."""
import os,subprocess,struct
import sys
sys.dont_write_bytecode=True
from pathlib import Path
from three import vectors
s=Path(os.environ['S'])
source=(s/'location.lsrk').read_text()
changes=[
 ('lossy',8,'s: fixed, c: 189','s: fixed, c: 188'),
 ('hash',1,'let i=loc_find(a: a, s: t, start: 0, c: 35)','let i=loc_find(a: a, s: t, start: 0, c: 36)'),
 ('policy-number',31,'if value<=3:', 'if value<=1:'),
 ('declaration-parent',26,'if n>=as_u64(loc_count(a: a, xs: rows)): return 0','if true: return 0'),
 ('reason',49,'b"UnknownParameter"','b"UnknownParam"'),
 ('index',47,'a[22]=a[22]+1','a[22]=a[22]+2'),
 ('same-identity',45,'if loc_same_identity(', 'if not loc_same_identity('),
 ('patterns',46,'b" overlaps "','b" intersects "'),
 ('policies',34,'if policy==0 or policy==3:', 'if policy==1 or policy==3:'),
 ('web',12,'accepted=loc_has(a: a, xs: keep, k: k)','accepted=false'),
 ('protocol',4,'b"%s"','b"%x"'),
 ('search',10,'if loc_eq(a: a, s: loc_decode(edit a: a, s: loc_sub(edit a: a, s: s, i: i, end: k), plus: true, mode: 2), t: name):','if false:'),
 ('canonical',0,'b"%2e", fold: true','b"%2f", fold: true'),
 ('owners',43,'if loc_get(a: a, p: ticket, i: 1)!=0:', 'if false:'),
 ('identity',31,'if policy==2:','if policy==3:'),
 ('hex',5,'return n+55','return n+87'),
 ('fragment',2,'if mode==2: return c==96','if mode==2: return true'),
 ('scheme',3,'b"https", fold: true','b"htxps", fold: true'),
 ('query-plus',9,'if plus and c==43:', 'if plus and c==44:'),
 ('percent',7,'if hi<16 and lo<16:', 'if hi<15 and lo<15:'),
 ('segment',6,'b".."','b".x"'),
 ('typed',13,'if kind==1:', 'if kind==123:'),
 ('placement',13,'if not loc_has(a: a, xs: loc_places(a: a, row: row), k: place):','if false:'),
 ('declarations',25,'if a[2]!=5 or a[10]==0:', 'if a[2]!=5 or a[10]!=0:'),
 ('redirect',23,'status!=301','status!=300'),
 ('elv',15,'!=0: version=2','!=0: version=1'),
 ('restore',16,'if version!=1 and version!=2:', 'if version!=3 and version!=2:'),
 ('projection',19,'presentation==2 and phone','presentation==2 and not phone'),
 ('back',21,'let _=loc_pop(edit a: a, projection: projection)','let _=loc_active(a: a, projection: projection)'),
 ('nested',40,'a[17]==40: return loc_nested_read','a[17]==43: return loc_nested_read'),
 ('prefix',41,'b"/at/", fold: false','b"/xx/", fold: false'),
 ('grouped',42,'a[17]==42: return loc_grouped_read','a[17]==43: return loc_grouped_read'),
]
def subset(op):
    path=s/f'seed-{op}.bin'
    with open(path,'wb') as f:
        for v in vectors():
            if v[0]!=op: continue
            f.write(struct.pack('<III',*v[:3]))
            for field in v[3:]:
                f.write(struct.pack('<I',len(field)))
                f.write(field)
    return path
failures=[]
for name,op,old,new in changes:
    if old not in source:
        failures.append((name,'missing anchor'));continue
    mutant=s/'mutated.lsrk'
    mutant.write_text(source.replace(old,new,1))
    wasm=s/'mutated.wasm'
    subprocess.run([os.environ['LASER'],'build',mutant,'--target=wasm32','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576','--release','--lean','-o',wasm],stdout=subprocess.DEVNULL,check=True)
    run=subprocess.run(['node','oracle/wasm.js',wasm,subset(op),'mutant'],capture_output=True,text=True)
    if run.returncode==1 and any(x.startswith('FAIL ') and x.split()[3]=='0' and x.split()[4] not in ('0','1') for x in run.stdout.splitlines()):
        print('REFUSED',name,run.stdout.splitlines()[0],flush=True)
    else:failures.append((name,run.stdout+run.stderr))
if failures:raise SystemExit(str(failures))
