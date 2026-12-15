"""Require a successful Lean build and an actual result mismatch on a real vector."""
import os,subprocess,struct
import sys
sys.dont_write_bytecode=True
from pathlib import Path
from three import vectors
s=Path(os.environ['S'])
source=(s/'location.lsrk').read_text()
changes=[
 ('r2-fallback',25,'if legacy:', 'if false:'),
 ('r3-f1-implied-pages',25,' or (loc_pages(a: a, row: target)!=0 and loc_capture_count(a: a, row: target)!=0)',''),
 ('r3-f2-leading-capture',25,'loc_split(edit a: a, s: loc_pattern(a: a, row: row), c: 47, start: 0)','loc_split(edit a: a, s: loc_pattern(a: a, row: row), c: 47, start: 1)'),
 ('r3-f3-notfound-pages',25,'if entry!=0:\n      let _=loc_set(edit a: a, p: row, i: 9, v: loc_val(a: a, e: entry))','if false:\n      let _=loc_set(edit a: a, p: row, i: 9, v: loc_val(a: a, e: entry))'),
 ('r3-f4-notfound-tab',25,'return loc_is(a: a, s: f, b: b"T") or loc_is(a: a, s: f, b: b"B")','return loc_is(a: a, s: f, b: b"T")'),
 ('r3-f5-framing',29,'loc_emit_text(edit a: a, dst: result, s: loc_key(a: a, e: e))','loc_append(edit a: a, s: result, t: loc_key(a: a, e: e))'),
 ('d6-tab-with-req',25,'if loc_is_tab(a: a, row: row) and loc_no_required(a: a, row: row):','if loc_is_tab(a: a, row: row):'),
 ('n1-stored-limit',16,'return loc_error(edit a: a, code: 11, detail: b"stored destinations", fix: b"store at most 64 destinations")','return loc_limit(edit a: a)'),
 ('n2-modal',19,'p: v, i: 11, v: modal','p: v, i: 11, v: 0'),
 ('n3-restore-insert',17,'loc_put(edit a: a, xs: loc_outlets(a: a, v: parent), k: loc_edge(a: a, v: v), v: v, tag: 0)','loc_push(edit a: a, xs: loc_outlets(a: a, v: parent), k: loc_edge(a: a, v: v), v: v)'),
 ('n4-inheritance',19,' and loc_tag(a: a, e: d)==loc_tag(a: a, e: p)',''),
 ('m01-scalar',8,'c==244 and d>=144','c==244 and d>144'),
 ('m02-surrogate',8,'c==237 and d>=160','c==237 and d>160'),
 ('m03-protocol-first',4,'for i in 0..<k:', 'for i in 1..<k:'),
 ('m04-bare-key',10,'if k>j: k=j','if false: k=j'),
 ('m05a-duplicate-target',23,' or loc_has(a: a, xs: mapping, k: dst)',''),
 ('m05b-capture',23,'if not loc_path_text(a: a, s: loc_key(a: a, e: s)): return 0','if false: return 0'),
 ('m15-overlap',23,'if loc_intersects(a: a, x: loc_val(a: a, e: prev), y: rule, typed: false):','if false:'),
 ('m14-leading-slash',23,'if checked and loc_byte(a: a, s: from, i: 0)!=47:', 'if false:'),
 ('m12-empty-pages',23,'if loc_count(a: a, xs: pages)==0: return false','if loc_count(a: a, xs: pages)==0: return true'),
 ('m13-prefix',12,'if i>=loc_len(a: a, s: t): return false','if i>=loc_len(a: a, s: t): return true'),
 ('m08-nodes',13,'const LOC_NODES: u32=64','const LOC_NODES: u32=65'),
 ('m22-pipe',0,' or c==124',''),
 ('m23-quote',2,' or c==34 or c==60',' or c==60'),
 ('m24-star',5,' and c!=42 and c!=39',' and c!=39'),
 ('m26-greater',0,' or c==62: return true',': return true'),
 ('m27-backtick',2,'if mode==2: return c==96','if mode==2: return false'),
 ('m06a-del',2,'c>126 or c==34','c>127 or c==34'),
 ('m06b-cr',0,'c!=10 and c!=13','c!=10'),
 ('m07-overflow',13,'if n>(18446744073709551615-d)/10: return false\n    n=n*10+d','n=n*%10+%d'),
 ('m09-dot-fold',0,'b"%2e", fold: true','b"%2e", fold: false'),
 ('m10-http-fold',3,'b"http", fold: true','b"http", fold: false'),
 ('m25-required-map',23,'if checked and loc_count(a: a, xs: mapping)!=loc_capture_count(a: a, row: target):','if false:'),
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
    return s/f'seed-{op}.bin'

# Write all operation subsets in one streaming pass, always replacing prior data.
from contextlib import ExitStack
with ExitStack() as stack:
    files={op:stack.enter_context(open(subset(op),'wb')) for _,op,_,_ in changes}
    for v in vectors():
        if v[0] not in files: continue
        f=files[v[0]]
        f.write(struct.pack('<III',*v[:3]))
        for field in v[3:]:
            f.write(struct.pack('<I',len(field)))
            f.write(field)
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
