import hashlib,json,os,platform,re,shutil,subprocess,sys
from pathlib import Path

s=Path(os.environ['S'])
laser=os.environ['LASER']
stock=s/'stock'
rust_tree=Path(os.environ['RUST_TREE']).resolve() if os.environ.get('RUST_TREE') else None
def revision(name,tree):
    if name=='exact3-pin' and os.environ.get('EXACT3_PIN'):
        return os.environ['EXACT3_PIN']
    if os.environ.get('KPORT'):
        return subprocess.check_output(['cat',Path(os.environ['KPORT'])/name],text=True).strip()
    return subprocess.check_output(['git','-C',tree,'rev-parse','HEAD'],text=True).strip()
def compiler():
    value=os.environ.get('K_PIN') or os.environ.get('LASER_PIN')
    if not value: value=revision('compiler-pin',Path(laser).resolve().parent)
    if os.environ.get('KPORT'): assert revision('compiler-pin',None)==value
    return value
start=compiler()
if Path(sys.argv[0]).name=="check.py":
    import snapshots
    base_matches=snapshots.verify()
build_only=sys.argv[1:]==['build']
if not build_only:
    rustc=subprocess.check_output(['rustc','--version'],text=True).strip()
    assert rustc.startswith('rustc 1.100.1 '),rustc
commands=[]
def run(*args,cwd=None,log=None,mutant=False):
    command=' '.join(map(str,args)).replace(laser,'$LASER')
    target=os.environ.get('CARGO_TARGET_DIR')
    if target: command=command.replace(target,'$CARGO_TARGET_DIR')
    commands.append(command.replace(str(s),'$S'))
    print(commands[-1],flush=True)
    proc=subprocess.run(args,cwd=cwd,capture_output=True,text=True)
    result=proc.stdout+proc.stderr
    if log: (s/log).write_text(result)
    if mutant:
        if proc.returncode and 'FAIL' in result and 'test_col_' in result: return
    elif not proc.returncode: return proc.stdout
    sys.exit(result[-3000:])

def workspace(root):
    root.mkdir(exist_ok=True)
    shutil.copytree(rust_tree/'store',root/'store',dirs_exist_ok=True)
    shutil.copyfile('oracle/Cargo.lock',root/'Cargo.lock')
    (root/'Cargo.toml').write_text('''[workspace]
members=["store/*"]
resolver="2"
[workspace.package]
edition="2021"
version="0.1.0"
license="MIT"
''')
    ex=root/'store/collection/examples'
    ex.mkdir(exist_ok=True)
    return ex
def literal(b):
    return 'b"'+''.join('\\x%02x'%v for v in b)+'"'

from pathlib import Path
api_dir=Path('vendor/collection-api')
def join_wire():
    apart=(api_dir/'apart.lsrk').read_text()
    origin=(api_dir/'origin.lsrk').read_text()
    clone=origin[:origin.index('fn ca_recovered(')]+origin[origin.index('fn ca_clone_row('):origin.index('fn ca_row_bytes(')]
    layout=(api_dir/'layout.lsrk').read_text()
    layout=layout[:layout.index('fn ca_apart_rows(')]+layout[layout.index('fn ca_open_layouts('):]
    layout+=apart[apart.index('fn ca_push('):apart.index('fn ca_stored(')]
    layout+=apart[:apart.index('fn ca_prefix_matches(')]+apart[apart.index('fn ca_apart_keys('):apart.index('fn ca_apart_puts(')]
    layout+=apart[apart.index('fn ca_stored('):apart.index('fn ca_encode_apart(')]+apart[apart.index('fn ca_same('):apart.index('fn ca_apart_value(')]
    return Path('vendor/api/store.lsrk').read_text()+'\n'+'\n'.join((api_dir/(name+'.lsrk')).read_text() for name in ['types','lib','wire','records','store','schema','descriptor'])+'\n'+clone+apart[apart.index('fn ca_encode_apart('):apart.index('fn ca_same(')]+apart[apart.index('fn ca_summary('):apart.index('fn ca_push(')]+apart[apart.index('fn ca_apart_value('):]+layout
ex=workspace(stock) if not build_only else None
number=Path('vendor/base/006/number.lsrk').read_text()
integer=number[number.index('@export_abi\npub fn base_integer'):number.index('@export_abi\npub fn base_digits')]
src=join_wire()+'\n'+integer+'\n'.join(Path(f+'.lsrk').read_text() for f in 'vendor/base/006/digest vendor/collection-api/digest storage layout checkpoint vendor/base/006/text vendor/base/006/radix coverage window_run origin_records served_page space job engine reclaim window window_read window_origin origin pages window_change tickets probe_rows probe_store probe_drive probe_output primary positions point_apply'.split())
# Snapshot 006 digest uses two spaces. Joined K permits a single style.
src=re.sub(r'^(?:  )+',lambda m:'\t'*(len(m[0])//2),src,flags=re.M)
module=s/'col.lsrk'
def check_names(code):
    names=re.findall(r'^(?:pub )?(?:fn|const|record|owner|sum) (\w+)',code,re.M)
    assert len(names)==len(set(names)),[name for name in names if names.count(name)>1]
    helpers=set(re.findall(r'\b((?:col|base|ca)_\w+)\(', code))
    assert not helpers-set(names),helpers-set(names)
check_names(src)
module.write_text(src)
run(laser,'build',module,'--release','--lean','--target=native64','--emit-abi',s/'native','--static-lib',s/'native/libcol.a',log='native.log')
if sys.argv[1:]==['bench']:
    shutil.copyfile('oracle/bench.rs',ex/'bench.rs')
    run('cargo','rustc','--offline','--locked','--release','-p','exact-collection','--example','bench','--','-L',s/'native','-l','static=col',cwd=stock,log='bench-build.log')
    run(sys.executable,'oracle/time_sample.py',Path(os.environ['CARGO_TARGET_DIR'])/'release/examples/bench',log='bench.log')
    print((s/'bench.log').read_text())
    sys.exit()
lean={}
for target in ['native64','wasm32']:
    j=json.loads(run(laser,'verify',module,'--lean','--target='+target,'--json',log=target+'.json'))
    assert j['ok'] and j['lean_certify_ok'] and j['verification_mode']=='lean4'
    a=j['lean_approved_sites']
    lean[target]=dict(approved=a,residual=j['lean_total_sites']-a,functions=j['total_fns'])
spans=Path('types.lsrk').read_text()+Path('bytes.lsrk').read_text()+Path('spans.lsrk').read_text()
owner=s/'spans.lsrk'
check_names(spans)
owner.write_text(spans)
run(laser,'build',owner,'--owner','ColSpans','--release','--lean','--emit-abi',s/'native','--static-lib',s/'native/libspans.a')
j=json.loads(run(laser,'verify',owner,'--lean','--json'))
assert j['ok'] and j['lean_certify_ok'] and j['verification_mode']=='lean4'
a=j['lean_approved_sites']
lean['spans_native']=dict(approved=a,residual=j['lean_total_sites']-a,functions=j['total_fns'])
writes='\n'.join(Path(f+'.lsrk').read_text() for f in 'vendor/api/store types bytes point'.split())
wsrc=s/'writes.lsrk'
check_names(writes)
wsrc.write_text(writes)
run(laser,'build',wsrc,'--owner','ColWrites','--release','--lean','--emit-abi',s/'native','--static-lib',s/'native/libwrites.a')
j=json.loads(run(laser,'verify',wsrc,'--lean','--json'))
assert j['ok'] and j['lean_certify_ok'] and j['verification_mode']=='lean4'
a=j['lean_approved_sites']
lean['writes_native']=dict(approved=a,residual=j['lean_total_sites']-a,functions=j['total_fns'])
import buffers
buffers.verify(laser,run,s,lean)
import owners
if build_only:
    print(owners.wasm(s,laser,run,spans,writes,literal))
    run(laser,'build',module,'--target=wasm32','--release','--lean','-o',s/'col.wasm')
    assert compiler()==start
    print(json.dumps(lean,indent=2))
    sys.exit()
r1=commands[:]
commands.clear()
owners.replay(s/'native',run)
shutil.copyfile('oracle/harvest.rs',ex/'harvest.rs')
shutil.copyfile("oracle/engine_cases.rs",ex/"engine_cases.inc")
from private import generate
generate(ex)
vectors=run('cargo','run','--offline','--locked','--quiet','-p','exact-collection','--example','harvest',cwd=stock,log='harvest.log')
host=stock/'store/file-host'
shutil.copyfile('oracle/worker.rs',host/'examples/worker.rs')
fixture=(stock/'store/collection/probe/tests.rs').read_text().split('fn a_reply_names_calls_from_before_its_apply() {',1)[1].split('    let records = lines(&out);',1)[0]
(host/'examples/output_case.inc').write_text(Path('oracle/output_case.rs').read_text().replace('/*fixture*/',fixture))
drive=(stock/'store/collection/probe/drive.rs').read_text()
fill=drive[drive.index('for (i, first) in (0..rows)'):drive.index('            let input = batch(')]
age=drive[drive.index('for (width, count, mode) in'):drive.index('                apply(engine, &self.input(')]
(host/'examples/drive_case.inc').write_text(Path('oracle/drive_case.rs').read_text().replace('/*fill*/','let mut seq=0;'+fill.replace('self.seq','seq')).replace('/*age*/',age))
with (host/'Cargo.toml').open('a') as manifest:
    manifest.write('\n[[example]]\nname="worker"\npath="examples/worker.rs"\n')
vectors+=run('cargo','run','--offline','--locked','--quiet','-p','exact-store-file-host','--features','profile-reads','--example','worker',cwd=stock,log='worker.log')
(s/'vectors.txt').write_text(vectors)
if Path('oracle/vectors.txt').read_bytes()!=vectors.encode():
    from itertools import zip_longest
    for i,(want,got) in enumerate(zip_longest(Path('oracle/vectors.txt').read_text().splitlines(True),vectors.splitlines(True)),1):
        if want!=got: sys.exit(f'Rust vector {i} changed: {str(want)[:128]} vs {str(got)[:128]}')
    sys.exit('Rust vector bytes changed')
from collections import defaultdict
cases=defaultdict(list)
for line in vectors.splitlines():
    name,raw=line.split()
    cases[name].append(bytes.fromhex(raw))
test=Path('oracle/replay.lsrk').read_text()+Path('oracle/page.lsrk').read_text()+Path('oracle/point_apply.lsrk').read_text()+Path('oracle/batch.lsrk').read_text()+Path('oracle/marks.lsrk').read_text()+Path('oracle/reap.lsrk').read_text()+Path('oracle/notice.lsrk').read_text()+Path('oracle/lease.lsrk').read_text()+Path('oracle/reader.lsrk').read_text()+Path('oracle/run.lsrk').read_text()+Path('oracle/engine.lsrk').read_text()+Path('oracle/worker.lsrk').read_text()+Path('oracle/page_ops.lsrk').read_text()+Path('oracle/limits.lsrk').read_text()+Path('oracle/requests.lsrk').read_text()
# Corrupt point following a long prefix and an otherwise valid interval.
# If the decoder restarts at offset zero, the prefix length looks like a tag.
prefix=b'\x00\x09'+bytes(65534)
bad_point=b''.join(len(part).to_bytes(4,'big')+part for part in (prefix,b'a',b'z'))+bytes(8)+b'\x01'
test=test.replace('BAD_JOB_POINT',literal(bad_point))
rows=cases['write']
trace=b''.join(bytes([len(row)])+row for row in rows)
wtest=Path('oracle/writes.lsrk').read_text().replace('TRACE',literal(trace)).replace('COUNT',str(len(rows)))
wseeds=[('if not price.probe: return 0','if false: return 0'),
        ('if limit<18446744073709551615: actual+=1','if limit<=18446744073709551615: actual+=1'),
        ('price.remaining-=1','price.remaining-=0'),('if collapse: price.submitted','if not collapse: price.submitted'),
        ('price.packet+=8+bytes','price.packet+=9+bytes'),('entries[j-1]=next','entries[j]=next'),
        ('if not deleted:','if deleted:'),('price.probe and packet>limit','price.probe and packet>1000')]
for i,(a,b) in enumerate([('','')]+wseeds):
    inp=s/'write_test.lsrk'
    assert not a or writes.count(a)==1,a
    inp.write_text(writes.replace(a,b)+wtest)
    run(laser,'test',inp,'--target=native64',log=f'write{i}.log',mutant=i!=0)
rows=cases['span']
trace=b''.join(bytes([len(row)])+row for row in rows)
span_test=Path('oracle/spans.lsrk').read_text().replace('TRACE',literal(trace)).replace('COUNT',str(len(rows)))
span_seeds=[('not adjacent and end==0','not adjacent and end==1'),('item.lo, key: lo)<=0','item.lo, key: lo)<0'),('item.lo, key: hi)<0','item.lo, key: hi)<=0')]
for i,(a,b) in enumerate([('','')]+span_seeds):
    inp=s/'span_test.lsrk'
    assert not a or spans.count(a)==1,a
    inp.write_text(spans.replace(a,b)+span_test)
    run(laser,'test',inp,'--target=native64',log=f'span{i}.log',mutant=i!=0)
predicates=test
for name,rows in cases.items():
    if name in ('span','write'): continue
    data=b''.join(len(v).to_bytes(4,'big')+v for v in rows)
    test+=f'''
@export_abi
pub fn test_col_{name}() -> bool:
	let data={literal(data)}
	var at: u32=0
	for i in 0..<{len(rows)}:
		let size=col_u32(src: data, at:)
		let rest=data.tail(at+4)
		if not col_case_{name}(rest.take(size)): return false
		at+=4+size
	return at==data.len
'''
replay=s/'replay.lsrk'
check_names(src+test)
replay.write_text(src+test)
import generated
comparisons=generated.compare(s,stock,laser,run,src,predicates)
run(laser,'test',replay,'--target=native64',log='test.log')
parity=(s/'test.log').read_text()
print(parity[-400:])
run(laser,'build',replay,'--target=wasm32','--release','--lean','-o',s/'replay.wasm',log='wasm.log')
wasm=int(run('node','oracle/wasm.js'))
wasm_arenas=owners.wasm(s,laser,run,spans,writes,literal)
seeds=[('tag: 67','tag: 66'),('b"head"','b"Head"'),('b"state"','b"State"'),
       ('family: 7, ordered','family: 6, ordered'),('src[17]>1','src[17]>255'),
       ('dst[0]=3','dst[0]=2'),('id>1 and (same','id>2 and (same'),
       ('if prior[5]!=0: state[6]','if prior[5]==0: state[6]'),
       ('high>=4294967294','high>=4294967295'),('page)>=prior[1]','page)>prior[1]'),
       ('if more: dst[32]=1','if more: dst[32]=0'),('offset==4294967295','offset==4294967294'),
       ('value: holding, width','value: shape+1, width'),('return col_eq(a: rows','return not col_eq(a: rows')]
seeds.extend([("src[0]>1: return 0","src[0]>2: return 0"),("src.len<=8: return false","src.len<8: return false"),("COL_ROW_CAP: u32=256","COL_ROW_CAP: u32=257"),("forward and r>b","forward and r<b"),("src[8]>2","src[8]>255"),("(seq==0)!=","(seq==1)!="),("src[8]!=2","src[8]!=3"),("dst[8]=2","dst[8]=3")])
seeds.extend([("if a!=b: return 0","if a!=b: return 1"),("dst[6]=11","dst[6]=12"),("charge+32>4096","charge+32>2048"),("state[1]>=1000","state[1]>=999"),("charge+17+","charge+18+")])
seeds.extend([('version>=generation or displaced','version>generation or displaced'),('words[0]>=generation','words[0]>generation'),('if tag>5: return false','if tag>4: return false'),('dst[at]=as_u8(tag)','dst[at]=as_u8(tag+1)')])
seeds.extend([('if seq<=head:', 'if seq<head:'),('if needs_strict and not strict','if needs_strict and strict'),('if completion==1 or owed','if completion==1 and owed'),('if completion==2: flags','if completion==1: flags'),('complete or steps==9','complete and steps==9'),('if reply==1 and not pressured','if reply==1 and pressured'),('if plan[0]!=0 or','if plan[0]==0 or'),('if prefix>plan[4]', 'if prefix<plan[4]'),('if found[0]>version','if found[0]>=version')])
seeds.extend([('repaired or base==prior','repaired and base==prior'),('if superseded and not refresh','if superseded and refresh'),('return a>0 and b>0','return a>=0 and b>0'),('dst[family.len]=0','dst[family.len]=1'),('count>=limit: return false','count>limit: return false'),('id!=bound: return 1','id==bound: return 1'),('at: 16)==counter','at: 16)!=counter'),('count<1 or count>8','count<1 or count>7'),('a: at,b: hi)<0','a: at,b: hi)<=0'),('stamp<=capture and','stamp<capture and')])
seeds.extend([('tag: 1,index: j','tag: 2,index: j'),('tag: u32=2','tag: u32=1'),('tag=3','tag=2'),('tag: 4,index: i','tag: 1,index: i')])
seeds.extend([('if count>=64: return 2','if count>=63: return 2'),('nonce+=1','nonce+=2'),
    ('before: not forward','before: forward'),('a: start,b: hi)<0','a: start,b: hi)<=0'),
    ('at: i+16)!=grant','at: i+16)==grant'),('at: i+16)==which','at: i+16)!=which'),
    ('if stamp<=col_u64(src: data,at: p+4)','if stamp>=col_u64(src: data,at: p+4)'),
    ('if newer!=0: return newer>capture','if newer!=0: return newer>=capture'),
    ('at: p+4)>col_ticket_oldest','at: p+4)>=col_ticket_oldest'),
    ('if stamp>col_ticket_oldest','if stamp<col_ticket_oldest')])
seeds.extend([('if pages: return 480','if pages: return 481'),('id%2==0): return 100','id%2==1): return 100'),('state[2]=id%16+1','state[2]=id%16+2'),('upper: false,width: 8','upper: false,width: 9'),('pattern%127','pattern%126'),('if end==rows: code','if end!=rows: code'),('i)*%7919','i)*%7920'),('if cursor==0 or dst.len<8','if cursor==1 or dst.len<8'),('(seconds&4294967295)*%1000000000','(seconds&4294967295)*%1000000001'),('key[6]==6: counts','key[6]!=6: counts'),('asked[1]+ranges','asked[1]+keys'),('totals[i]+given[i]','totals[i]+given[0]'),('worker[i]<=arrival','worker[i]<arrival')])
seeds.extend([('view[0]=target','view[0]=old'),('return physical.len-5','return physical.len-6'),('state[8]=1001','state[8]=1000'),('if space==active or space==target','if space!=active or space!=target'),('state[9]=1','state[9]=0'),('span[0]=at+4','span[0]=at+3')])
seeds.extend([('if only_row: return ca_write_row','if not only_row: return ca_write_row'),('if tag>6 or (tag','if tag>5 or (tag'),('if h[sums]==0:','if h[sums]!=0:'),('v: h[root+3],width: 8','v: h[root+4],width: 8'),('if src[0]!=1 and (src[0]!=2','if src[0]!=1 and (src[0]!=3'),('h[root+4]=stamp','h[root+4]=generation'),('if r.pos!=src.len: return CA_TRAILING','if r.pos!=src.len: return CA_LENGTH')])
seeds.extend([('if more: state[2]=1','if more: state[2]=0'),('return active!=0 or staging!=0','return active!=0 and staging!=0')])
seeds.extend([('hi[n-1]=hi[n-1]+1','hi[n-1]=hi[n-1]+2'),
    ('if after.len<prefix.len','if after.len<=prefix.len'),
    ('if next!=255-zero','if next==255-zero'),('if desc: flip=255','if desc: flip=0'),
    ('if kind==2:\n\t\t\tpayload=payload^CA_SIGN','if kind==1:\n\t\t\tpayload=payload^CA_SIGN'),
    ('if src[end]!=1','if src[end]==1'),('if src[end]==0: return 3','if src[end]==0: return 4'),
    ('id:,family: 1,ordered: false,edit dst:)','id:,family: 3,ordered: false,edit dst:)'),
    ('at: n+size,value: generation','at: n+size,value: 0'),
    ('if h[as_u32(h[root+1])]!=h[c]','if h[as_u32(h[root+1])]==h[c]'),
    ('if not ca_fill_row(edit h:', 'if ca_fill_row(edit h:'),
    ('if marked[i]!=0: return i','if marked[i]==0: return i'),
    ('return length==0','return length!=0'),('host_failure or not outer_failed','host_failure and not outer_failed'),
    ('if found: return col_version','if not found: return col_version')])
seeds.extend([('count==0 or h[as_u32(h[c+5])]','count!=0 or h[as_u32(h[c+5])]'),
    ('h[7]+=as_u64(n)','h[7]+=as_u64(n)+1')])
seeds.extend([('limit=1020','limit=1024'),('limit: room)\n\tif part==0 or','limit: room+1)\n\tif part==0 or')])
seeds.extend([('if not marked: a.phase=5','if marked: a.phase=5'),
    ('if phase==5:\n\t\tif h[a.stored]', 'if phase==2:\n\t\tif h[a.stored]'),
    ('if found: return ca_error(edit h:,code: 113','if not found: return ca_error(edit h:,code: 113'),
    ('if ca_is_paged(h:,bytes: stored)','if not ca_is_paged(h:,bytes: stored)'),
    ('if a.first>4294967295','if a.first<4294967295'),
    ('if phase==4: family=6','if phase==4: family=5'),
    ('h[values]!=h[a.keys] or h[cs]!=h[values]','h[values]==h[a.keys] or h[cs]!=h[values]'),
    ('if phase==3: return ca_probe_layout','if phase==2: return ca_probe_layout'),
    ('why: ca_store_refusal(code: failure-1))\n\tif phase==5','why: 17)\n\tif phase==5'),
    ('if n!=0 or local:', 'if n!=0 and local:')])
seeds.extend([('state[0]=displaced','state[0]=displaced+1'),
    ('if h[p+1]<h[best+1]','if h[p+1]<=h[best+1]'),
    ('h[p+4]=as_u64(pressure)','h[p+4]=as_u64(not pressure)'),
    ('h[p+1]<=after: break','h[p+1]>=after: break'),
    ('if i==p: continue','if i>=p: continue'),
    ('if cover!=0:\n\t\teffect','if cover==0:\n\t\teffect'),
    ('result[0]=off+cursor+4','result[0]=off+cursor+3'),
    ('if source.len<2 or source[0]==0','if source.len<2 or source[0]==1'),
    ('if key.len!=15:', 'if key.len==15:'),
    ('let right=col_family_key(id:,family: 5','let right=col_family_key(id:,family: 6'),
    ('if state[2]!=0: return state[2]','if state[2]!=0: return 0'),
    ('or hi.len<7: return 17\n\tif failure!=0: return ca_store_refusal(code: failure-1)','or hi.len<7: return 17\n\tif failure!=0: return 17'),
    ('at: n,value: generation)','at: n,value: generation+1)'),
    ('if key.len<=8: return 0\n\treturn key.len-8','if key.len<=8: return 0\n\treturn key.len-7')])
seeds.extend([('if ca_key_ascending(h:, c:)==projected','if ca_key_ascending(h:, c:)!=projected'),
    ('if projected: return 305','if not projected: return 305'),
    ('if code==102: return 302','if code==102: return 303'),
    ('h[5]=307','h[5]=308'),
    ('s: app) or not col_blob_same','s: app) and col_blob_same'),
    ('dst[at+12]=as_u8(h[c+1])','dst[at+12]=as_u8(h[c+1]+1)'),
    ('dst[cursor+4]=as_u8(h[item+1])','dst[cursor+4]=as_u8(h[item+1]+1)'),
    ('if n>installed.len-13-a','if n<installed.len-13-a'),
    ('if not col_shape_whole(src: installed','if col_shape_whole(src: installed'),
    ('return 306\n','return 308\n'),
    ('s: name): return 302','s: name): return 304'),
    ('if count!=3 or layout_size!=0','if count!=3 and layout_size!=0'),
    ('else if has_head:', 'else if not has_head:'),
    ('if has_head and col_origin_decode','if not has_head and col_origin_decode'),
    ('if found:\n\t\th[5]=308','if not found:\n\t\th[5]=308'),
    ('if uncertain: return 309','if uncertain: return 307'),
    ('if failure<=7: return 400+failure','if failure<7: return 400+failure'),
    ('if not creating and failure==7','if creating and failure==7')])
seeds.extend([('if tag==4:\n\t\tkey=ca_position_key','if tag==3:\n\t\tkey=ca_position_key'),
    ('if length!=0 or key.len<19','if length==0 or key.len<19'),
    ('if not linked: return 1','if linked: return 1'),
    ('if col_projection(edge:', 'if not col_projection(edge:'),
    ('if h.len<8 or count!=as_u64(h[0])','if h.len<8 or count==as_u64(h[0])'),
    ('if command==3: return 4','if command==3: return 5'),
    ('if not col_eq(a: position,b: data.tail(start)','if col_eq(a: position,b: data.tail(start)'),
    ('if h[4]!=0: return h[0]-i','if h[4]==0: return h[0]-i'),
    ('h[2]==0 and h[3]==h[0]','h[2]==0 and h[3]!=h[0]')])
seeds.extend([('return as_u64(h[0])+1','return as_u64(h[0])+2'),('count[0]+=1\n\treturn true','count[0]+=2\n\treturn true')])
seeds.extend([('h[13]=seq\n','h[13]=seq+1\n'),
    ('if tag==0 and exists: return 311','if tag==1 and exists: return 311'),
    ('if not exists: return 312','if exists: return 312'),
    ('if h[point]!=0: return as_u32(h[point])','if h[point]!=0: return 1'),
    ('h[slot+4]=2','h[slot+4]=0'),
    ('h[root+4]=h[13]\n\t\tif h[11]', 'h[root+4]=0\n\t\tif h[11]'),
    ('if present!=(h[15]<h[19])','if present==(h[15]<h[19])'),
    ('if h[p+5]!=0:', 'if h[p+5]==0:'),
    ('h[17]=as_u64(i)\n','h[17]=as_u64(i)+1\n'),
    ('if h[11]==0 and i%2==1','if h[11]==0 and i%2==0'),
    ('if h[11]==0: s=i/2','if h[11]==0: s=0'),
    ('if h[p+1]==0: return 1','if h[p+1]==0: return 2'),
    ('cmp<0 or (cmp==0 and tag==2)','cmp>0 or (cmp==0 and tag==2)'),
    ('if after: return 3','if not after: return 3'),
    ('if reverse: hi[6]=1','if reverse: hi[6]=2')])
seeds.extend([('generation==0 and same and stamp>0 and stamp<=seq','generation==0 and same and stamp>=0 and stamp<=seq'),
    ('generation==0 and same and stamp>0 and stamp<=seq','generation==0 and same and stamp>0 and stamp<seq'),
    ('same: ca_key_same(h:,a: key,b: saved)','same: not ca_key_same(h:,a: key,b: saved)')])
seeds.extend([
    ('if h[c+7]!=0: return ca_error', 'if h[c+7]==0: return ca_error'),
    ('h[f+1]!=1 or h[o+1]!=0', 'h[f+1]!=1 and h[o+1]!=0'),
    ('h[6]=COL_NONE', 'h[6]=0'),
    ('if c==0:\n\t\th[1]=0', 'if c!=0:\n\t\th[1]=0'),
    ('if h[ids]==0: return ca_error', 'if h[ids]!=0: return ca_error'),
    ('if code==2: return ca_error(edit h:,code: 116', 'if code!=2: return ca_error(edit h:,code: 116'),
    ('if head.len!=8: why=17', 'if head.len==8: why=17'),
    ('if i==1: family=8', 'if i==1: family=9'),
    ('if col_u64(src: head,at: 0)==0: return 0', 'if col_u64(src: head,at: 0)!=0: return 0'),
    ('if not col_eq(a: name,b: head', 'if col_eq(a: name,b: head'),
    ('if not col_eq(a: digest,b: head', 'if col_eq(a: digest,b: head'),
    ('if layout.len%4==1 and', 'if layout.len%4==2 and'),
    ('layout.len>=54 and layout.len%4==2', 'layout.len>54 and layout.len%4==2'),
    ('if not col_eq(a: fields,b: layout.take', 'if col_eq(a: fields,b: layout.take'),
    ('if state[1]>state[8]', 'if state[1]<state[8]'),
    ('(state[8]!=0)!=has_state', '(state[8]!=0)==has_state'),
    ('opening and saved==7', 'opening and saved==21'),
    ('if found: return 115', 'if not found: return 115'),
    ('if phase==54: return 50', 'if phase==54: return 51'),
    ('if state[8]==0: return 54', 'if state[8]!=0: return 54'),
    ('staging: as_u32(state[5])): return 52', 'staging: as_u32(state[5])): return 51')])
seeds.extend([
    ('if digest.len!=32 or not ca_utf8(app) or not ca_utf8(name): return 0', 'if false: return 0')])
seeds.extend([
    ('if not batch:\n\t\t\tflags[0]=0', 'if batch:\n\t\t\tflags[0]=0'),
    ('if part and flags[1]!=0', 'if part and flags[1]==0'),
    ('phase==1 and reply==1 and part', 'phase==1 and reply==2 and part'),
    ('flags[1]=as_u32(phase==2)', 'flags[1]=as_u32(phase==1)'),
    ('if reply!=0: return 5', 'if reply==0: return 5'),
    ('rank[0]=value', 'rank[0]=0'),
    ('if tag!=0: return 3', 'if tag==0: return 3'),
    ('if next==COL_NONE: return 4', 'if next!=COL_NONE: return 4'),
    ('rank[0]=state[3]', 'rank[0]=next'),
    ('if load==3: return 2', 'if load==2: return 2'),
    ('load==1 and head==0', 'load==1 and head!=0'),
    ('load==2 and state[1]==1', 'load==2 and state[1]!=1'),
    ('plan[2]!=0 and state[2]!=0', 'plan[2]!=0 or state[2]!=0'),
    ('state[6]!=COL_NONE or state[7]!=COL_NONE', 'state[6]!=COL_NONE and state[7]!=COL_NONE'),
    ('if not staged or more!=token', 'if staged or more!=token'),
    ('if not writes: return 2', 'if writes: return 2'),
    ('seq[0]=head+1', 'seq[0]=head+2'),
    ('at: fields.len,value: source', 'at: fields.len,value: source+1'),
    ('if not insert: return 0', 'if insert: return 0'),
    ('if col_blob_same(h:,p:,s: key): return 1', 'if not col_blob_same(h:,p:,s: key): return 1'),
    ('if id!=bound: return 8', 'if id==bound: return 8'),
    ('if not authority: return 13', 'if authority: return 13'),
    ('if limit==0: return 1', 'if limit!=0: return 1'),
    ('if visible<limit: return visible', 'if visible>limit: return visible'),
    ('if retires and success: flags', 'if retires or success: flags'),
    ('wanted.len==33 and col_eq', 'wanted.len==33 or col_eq'),
    ('cursor[0]=2+as_u64(ranked)', 'cursor[0]=2+as_u64(not ranked)'),
    ('if cursor[1]>=count:', 'if cursor[1]>count:'),
    ('if fresh:\n\t\t\tcursor[0]', 'if not fresh:\n\t\t\tcursor[0]')])
seeds.extend([
    ('h[q+k]=h[p+k]', 'h[q+k]=h[p]'),
    ('return 2*h[7]+1', 'return 2*h[7]+2'),
    ('return 2*h[p+1]', 'return 2*h[p+1]+1'),
    ('if count!=1: return 17', 'if count==1: return 17'),
    ('if error!=0: return ca_store_refusal(code: error-1)', 'if error!=0: return 17'),
    ('h[v+3]=h[v+1]', 'h[v+3]=0'),
    ('if position and length: return 4', 'if position or length: return 4'),
    ('if number: return 5', 'if number: return 9'),
    ('h[14]=as_u64(h[old+3]==old_generation)', 'h[14]=as_u64(h[old+3]!=old_generation)'),
    ('h[12]=1\n\t\t\treturn 2', 'h[12]=1\n\t\t\treturn 3'),
    ('h[15]=5+h[14]', 'h[15]=6-h[14]'),
    ('held=as_u32(h[old+5])', 'held=ca_vec(edit h:,n: 0)'),
    ('effect=3\n\t\tif h[12]', 'effect=2\n\t\tif h[12]'),
    ('if ca_same(h:,old: as_u32(h[old])', 'if not ca_same(h:,old: as_u32(h[old])'),
    ('h[16]=as_u64(not col_eq(a: old_order', 'h[16]=as_u64(col_eq(a: old_order'),
    ('h[root+3]=generation\n\th[root+4]=seq', 'h[root+3]=generation+1\n\th[root+4]=seq'),
    ('h[root+4]=seq\n\th[root+5]', 'h[root+4]=seq+1\n\th[root+5]'),
    ('if h[19]<h[list]', 'if h[19]>h[list]'),
    ('h[10]==0 or h[16]!=0', 'h[10]==0 and h[16]!=0'),
    ('h[10]!=0 and h[16]!=0', 'h[10]!=0 or h[16]!=0'),
    ('if h[9]!=0: return 5', 'if h[9]==0: return 5'),
    ('counts[effect-1]+=1', 'counts[effect-1]+=2'),
    ('if key==0: return 4', 'if key==0: return 3'),
    ('if size>SAPI_MAX_BATCH_BYTES: return 3', 'if size<SAPI_MAX_BATCH_BYTES: return 3'),
    ('h[c+1]!=0 or ca_owner(h:,d:,id:)!=0', 'h[c+1]!=0 and ca_owner(h:,d:,id:)!=0'),
    ('if kind==1 or kind==2: return kind', 'if kind==1 and kind==2: return kind'),
    ('total+=sizes[i]', 'total+=sizes[0]')])
seeds.extend([
    ('let c=ca_bound(edit h:,d:,source:,id:)\n\tif c==0: return 8', 'let c=ca_bound(edit h:,d:,source:,id:)\n\tif c!=0: return 8'),
    ('if not hole: return 3', 'if hole: return 3'),
    ('if issuer!=source or target!=id', 'if issuer!=source and target!=id'),
    ('h[7]=1\n\t\treturn 4', 'h[7]=0\n\t\treturn 4'),
    ('if holes and not checked', 'if holes and checked'),
    ('if holes and hidden', 'if holes and not hidden'),
    ('log[3+log[0]]=effect', 'log[3+log[0]]=effect+1'),
    ('if present and stamp>capture', 'if present and stamp>=capture'),
    ('if phase==1:\n\t\tif generation==live: return 3', 'if phase==1:\n\t\tif generation!=live: return 3'),
    ('if protected: return 3', 'if not protected: return 3'),
    ('let matches=ca_starts(h:,v: order,prefix:)', 'let matches=not ca_starts(h:,v: order,prefix:)'),
    ('hi:,prefix: matches,unique:)', 'hi:,prefix: matches,unique: not unique)'),
    ('dst: upper,at: n,src: hi', 'dst: upper,at: n,src: lo'),
    ('if order.len<prefix.len: return false', 'if order.len<prefix.len: return true')])
seeds.extend([
    ('if mode==1 and ca_cmp', 'if mode==0 and ca_cmp'),
    ('c:,pos:)\n\t\tif at==0: return false', 'c:,pos:)\n\t\tif at!=0: return false'),
    ('if tag==1 or tag==2:\n\t\t\t\tlet order', 'if tag==1 and tag==2:\n\t\t\t\tlet order'),
    ('if not found or base_compare(a: k,b: key)>=0', 'if not found or base_compare(a: k,b: key)>0'),
    ('if value.len!=9 or value[0]>1: return false\n\t\tanswer', 'if value.len==9 or value[0]>1: return false\n\t\tanswer'),
    ('key: hi,upper: not before', 'key: hi,upper: before'),
    ('if before: return 2\n\treturn 1', 'if before: return 1\n\treturn 1'),
    ('if state: return 1\n\treturn 2', 'if state: return 2\n\treturn 2'),
    ('as_u64(version<current and not covered)', 'as_u64(version<=current and not covered)'),
    ('base_compare(a: lo,b: cut)<0 and base_compare(a: cut,b: hi)<0', 'base_compare(a: lo,b: cut)<=0 and base_compare(a: cut,b: hi)<0'),
    ('if mode==1: h[p+4]=1', 'if mode!=1: h[p+4]=1'),
    ('pair[1]=as_u64(suffix.len-8)', 'pair[1]=as_u64(suffix.len-7)'),
    ('mode==0 or h[p+7]!=0', 'mode==0 or h[p+7]==0'),
    ('if state[2]==18446744073709551615: return 16', 'if state[2]!=18446744073709551615: return 16'),
    ('step==10 and not runs', 'step==10 and runs'),
    ('state[3]!=0 and state[4]==generation', 'state[3]!=0 and state[4]!=generation'),
    ('ids[2*as_u32(state[1])]=state[2]', 'ids[2*as_u32(state[1])]=0'),
    ('if ids[1+2*i]==as_u64(id)', 'if ids[1+2*i]!=as_u64(id)'),
    ('if host: return 3\n\tif budget', 'if host: return 2\n\tif budget'),
    ('cut.len>1016-prefix.len', 'cut.len>=1016-prefix.len'),
    ('if stored or col_marks_retired', 'if stored and col_marks_retired'),
    ('if mode==3: h[p+5]=1', 'if mode!=3: h[p+5]=1'),
    ('if end>h.len or h.len-end<8', 'if end>h.len or h.len-end<=8'),
    ('if row: return 4\n\t\treturn 3', 'if row: return 3\n\t\treturn 3')])
seeds.extend([
    ('if h[17]==5:\n\t\th[8]=4', 'if h[17]!=5:\n\t\th[8]=4'),
    ('h[21]=1000-h[0]', 'h[21]=999-h[0]'),
    ('if h[8]==0:\n\t\t\t\th[19]', 'if h[8]!=0:\n\t\t\t\th[19]'),
    ('if h[9]!=0: generation=h[10]', 'if h[9]==0: generation=h[10]'),
    ('if base_compare(a: low,b: high)>=0', 'if base_compare(a: low,b: high)>0'),
    ('if h[11]!=0:\n\t\tlet after', 'if h[11]==0:\n\t\tlet after'),
    ('h[8]=1\n\t\th[9]=h[12]', 'h[8]=0\n\t\th[9]=h[12]'),
    ('h[6]=1\n\t\t\treturn 6', 'h[6]=0\n\t\t\treturn 6'),
    ('if code==8: h[22]=1', 'if code==8: h[22]=0'),
    ('else if value.len==0:\n\t\t\tcode=col_reap_row', 'else if value.len!=0:\n\t\t\tcode=col_reap_row'),
    ('if heap[fields]!=0:\n\t\tlet p=', 'if heap[fields]==0:\n\t\tlet p='),
    ('h[5]=1+h[2]', 'h[5]=2+h[2]'),
    ('cur[width+i]=cur[i]', 'cur[width+i]=0'),
    ('h[13]=found[0]', 'h[13]=0'),
    ('if h[4]!=0:\n\t\t\t\th[7]=1', 'if h[4]==0:\n\t\t\t\th[7]=1'),
    ('h[23]>=h[1]', 'h[23]+20>=h[1]'),
    ('if uncertain: return 1\n\tif origin: return 2', 'if uncertain: return 2\n\tif origin: return 2'),
    ('if ids[i]==id: return 4+i', 'if ids[i]==id: return 5+i'),
    ('if next>4096:', 'if next>=4096:'),
    ('if h[0]>=1000: return 6', 'if h[0]>1000: return 6'),
    ('6*count+size', '7*count+size'),
    ('if h[1]+4*count+size>', 'if h[1]+3*count+size>')])
seeds.extend([
    ('if h[p+2]==0: h[p+2]=as_u64(used)+1', 'if h[p+2]==0: h[p+2]=as_u64(used)+2'),
    ('let after=(bound==1)==upper', 'let after=(bound==1)!=upper'),
    ('h[i]=h[i+8]', 'h[i]=h[i+7]'),
    ('if h[p+6]==0: return 0', 'if h[p+6]!=0: return 0'),
    ('if kind==2 and value==id: return 2', 'if kind==2 and value!=id: return 2'),
    ('d:,source: value,id:)!=0', 'd:,source: value,id:)==0'),
    ('if kind==1: return 1\n\t\t\tif kind==2', 'if kind==1: return 0\n\t\t\tif kind==2'),
    ('if ready and not supplied:', 'if ready and supplied:'),
    ('charge>4194304-bytes[0]-size', 'charge>=4194304-bytes[0]-size'),
    ('if not present: return 1\n\tvar charge', 'if present: return 1\n\tvar charge'),
    ('if not ready: return 0\n\treturn size+field', 'if ready: return 0\n\treturn size+field'),
    ('return ca_starts(h:,v: order,prefix:)', 'return not ca_starts(h:,v: order,prefix:)'),
    ('if not put or key.len<19', 'if put or key.len<19'),
    ('base_compare(a: low,b: pos)<0 and base_compare(a: pos,b: high)<0', 'base_compare(a: low,b: pos)<=0 and base_compare(a: pos,b: high)<0'),
    ('key.len>=7 and key[6]==6', 'key.len>=7 and key[6]!=6'),
    ('if list==0 or h[list]==0: return 0', 'if list==0 or h[list]!=0: return 0'),
    ('if covered!=(state==1)', 'if covered==(state==1)'),
    ('id==target and (kind==3', 'id!=target and (kind==3'),
    ('base_compare(a: lo,b: right)<=0', 'base_compare(a: lo,b: right)<0'),
    ('if coverage or not commit', 'if coverage and not commit'),
    ('if held or entering or pending', 'if held or not entering or pending'),
    ('not has or grant==current', 'not has and grant==current'),
    ('target==id and selected', 'target!=id and selected')])
seeds.extend([
    ('h[1]=session[0]+1\n\th[2]=1', 'h[1]=session[0]+1\n\th[2]=2'),
    ('if h[4]!=0: return 2\n\tif h[9]==0', 'if h[4]==0: return 2\n\tif h[9]==0'),
    ('same and not reusable and forward==direction', 'same and not reusable and forward!=direction'),
    ('h.len>=15 and h[4]==0 and h[9]!=0', 'h.len>=15 and h[4]==0 and h[9]==0'),
    ('if explicit or h[8]==0 or not same', 'if explicit or h[8]==0 or same'),
    ('if repair: h[14]=base', 'if repair: h[14]=0'),
    ('h[5]=h[2]\n\th[6]=as_u64(repair)', 'h[5]=0\n\th[6]=as_u64(repair)'),
    ('if (action&2)!=0:\n\t\th[7]=base', 'if (action&2)!=0:\n\t\th[7]=0'),
    ('if (command&4)!=0: return 2', 'if (command&4)==0: return 2'),
    ('if h[8]!=0: return 2\n\treturn 1', 'if h[8]==0: return 2\n\treturn 1'),
    ('if session[2]!=0: return 2', 'if session[2]==0: return 2'),
    ('if session[0]==18446744073709551615', 'if session[0]!=18446744073709551615'),
    ('or not col_notice_end(has:', 'or col_notice_end(has:'),
    ('session[2]!=0 and session[0]==id', 'session[2]!=0 and session[0]!=id'),
    ('if point: return 1\n\tif prior', 'if point: return 2\n\tif prior'),
    ('if equal: return 1\n\tif h[2]', 'if equal: return 0\n\tif h[2]'),
    ('if h[12]!=0: return plan|4', 'if h[12]==0: return plan|4'),
    ('if not selection:\n\t\th[11]=0', 'if selection:\n\t\th[11]=0'),
    ('if kind==3:\n\t\t\th[10]=1', 'if kind!=3:\n\t\t\th[10]=1'),
    ('if h.len<15 or h[2]==18446744073709551615: return false', 'if h.len<15 or h[2]!=18446744073709551615: return false')])
seeds.extend([
    ('if h[2]==h[3]: return 5', 'if h[2]!=h[3]: return 5'),
    ('numbered: points and h[1]!=0', 'numbered: points and h[1]==0'),
    ('if not loaded: return 6', 'if loaded: return 6'),
    ('h[8]=h[2]-h[3]', 'h[8]=h[2]+h[3]'),
    ('if col_eq(a: at,b: hi): return 0', 'if not col_eq(a: at,b: hi): return 0'),
    ('h[11]+8>=as_u64(key.len)', 'h[11]+2>=as_u64(key.len)'),
    ('let suffix=key.tail(as_u32(h[11]))', 'let suffix=key.tail(as_u32(h[11])-1)'),
    ('value[2]=col_u64(src: data,at: at+4+n)', 'value[2]=col_u64(src: data,at: at+3+n)'),
    ('h[4]=generation\n\t\th[0]=2', 'h[4]=0\n\t\th[0]=2'),
    ('if not marked: return 1\n\tlet root', 'if marked: return 1\n\tlet root'),
    ('if old.len!=0:', 'if old.len==0:'),
    ('if present:\n\t\tlet part=ca_bytes', 'if not present:\n\t\tlet part=ca_bytes'),
    ('return code\n\n// Record the row completion', 'return 2\n\n// Record the row completion'),
    ('((bits>>52)&2047)!=2047', '((bits>>52)&2047)==2047'),
    ('id==target and same and prefix', 'id==target and not same and prefix'),
    ('if ticket: return 2', 'if ticket: return 3'),
    ('if deleted: return 1\n\tif ready', 'if deleted: return 2\n\tif ready'),
    ('base_compare(a: lo,b: position)<0', 'base_compare(a: lo,b: position)<=0'),
    ('present and held==wanted', 'present and held!=wanted'),
    ('wanted==actual and col_eq(a: expected', 'wanted==actual or col_eq(a: expected'),
    ('return keys==values', 'return keys!=values'),
    ('h[9]+12+as_u64(suffix.len)>as_u64(data.len)', 'h[9]+12+as_u64(suffix.len)>=as_u64(data.len)')])
seeds.extend([
    ('h[p]): return 0\n\treturn w.pos', 'h[p]): return 0\n\treturn w.pos-1'),
    ('edit w:,v: h[p+2]): return 0', 'edit w:,v: h[p+1]): return 0'),
    ('bits<=9223372036854775808', 'bits<9223372036854775808'),
    ('if forward!=was', 'if forward==was'),
    ('before>index or after>count-index-1', 'before>=index or after>count-index-1'),
    ('after>count-index-1', 'after>=count-index-1'),
    ('count-index-1-after>64', 'count-index-1-after>=64'),
    ('index-before>64', 'index-before>=64'),
    ('position[position.len-1]=2', 'position[position.len-1]=1'),
    ('if forward==side: extra=128', 'if forward==side: extra=127'),
    ('as_u64(before)+as_u64(after)+1', 'as_u64(before)+as_u64(after)+2'),
    ('if left<before: counts', 'if left>before: counts'),
    ('if right<after: counts', 'if right>after: counts'),
    ('if i==as_u32(forward): extra=128', 'if i==as_u32(forward): extra=129'),
    ('if requested!=4294967295: n', 'if requested==4294967295: n'),
    ('if n<counts[i]: n', 'if n>counts[i]: n'),
    ('if n>available: n=available', 'if n<available: n=available'),
    ('if i<=left: return 2*i-1', 'if i<left: return 2*i-1'),
    ('if i-left<=right: return 2*(i-left)', 'if i-left<right: return 2*(i-left)'),
    ('anchor and low and high and left==right', 'anchor and low and high and left!=right'),
    ('not lease or coverage: return 0', 'not lease and coverage: return 0'),
    ('if stationary: return 2', 'if stationary: return 1'),
    ('if low_end: return 1', 'if low_end: return 0'),
    ('if identity<count: return identity+1', 'if identity<=count: return identity+1'),
    ('if lower<count: return lower+1', 'if lower<=count: return lower+1'),
    ('if not checked: return 5', 'if checked: return 5'),
    ('if located: return 6', 'if located: return 7'),
    ('if gap: return 2\n\tif fallback', 'if gap: return 1\n\tif fallback'),
    ('if fallback: return 3', 'if fallback: return 0'),
    ('if retained>aim: aim=retained', 'if retained<aim: aim=retained'),
    ('if available>aim: result[1]=aim+1', 'if available>aim: result[1]=aim'),
    ('if open and available<aim:', 'if open and available<=aim:'),
    ('if count==length and stopped', 'if count==length or stopped'),
    ('or (local and prior)', 'or (local or prior)')])
seeds.extend([
    ('after>4294967294 or before>4294967294-after', 'after>4294967294 and before>4294967294-after'),
    ('4294967294-after or center>18446744073709551611', '4294967294-after and center>18446744073709551611')])
seeds.extend([
    ('count!=2 or (not head and state)', 'count==2 or (not head and state)'),
    ('not head and state): return false', 'head and state): return false'),
    ('return col_head(found: head,value:', 'return col_head(found: not head,value:'),
    ('return ca_validate_schema(spec:,local:,edit h:)', 'return ca_validate_schema(spec:,local: not local,edit h:)'),
    ('if origin or h.len<8 or h[5]==0', 'if not origin or h.len<8 or h[5]==0'),
    ('if mode==0: list=as_u32(h[d])', 'if mode==1: list=as_u32(h[d])'),
    ('if owner==0: return false', 'if owner!=0: return false'),
    ('result[1]=as_u32(h[owner])', 'result[1]=as_u32(h[owner])+1'),
    ('result[0]=i\n\treturn true', 'result[0]=i+1\n\treturn true'),
    ('return seq<=head', 'return seq<head'),
    ('if not col_eq(a: prior,b: expected): return 7', 'if col_eq(a: prior,b: expected): return 7'),
    ('mode==1 and origin', 'mode!=1 and origin'),
    ('if uncertain: return 2\n\tif mode', 'if not uncertain: return 2\n\tif mode'),
    ('if empty: return 1\n\t\tif origin', 'if empty: return 3\n\t\tif origin'),
    ('bound and want!=actual', 'bound and want==actual'),
    ('if marked: return 2\n\t\treturn 1', 'if marked: return 1\n\t\treturn 1'),
    ('if not present: return 0\n\tif generation==live: return 3', 'if not present: return 0\n\tif generation!=live: return 3'),
    ('if step==3 and layout: return 4', 'if step==3 or layout: return 4'),
    ('if kind==0: return flags|2', 'if kind==0: return flags|1'),
    ('if kind==1 and failed: return flags|12', 'if kind==1 and failed: return flags|4'),
    ('return (flags&2)|28', 'return (flags&2)|24'),
    ('if kind==3: return flags|48', 'if kind==3: return flags|16'),
    ('if drain or owed: return 1', 'if drain and owed: return 1'),
    ('if drain: return 1\n\t\t\treturn 2', 'if not drain: return 1\n\t\t\treturn 2'),
    ('if advance: return 2', 'if not advance: return 2'),
    ('if step>=3 and step<=5: return step+1', 'if step>3 and step<=5: return step+1'),
    ('if oversize and reported==limit', 'if oversize or reported==limit'),
    ('if kind==2 and empty: return 0', 'if kind==2 and empty: return 1'),
    ('if strict or kind!=0: return 1', 'if strict and kind!=0: return 1'),
    ('if step==1: return 3\n\tif step==2: return 4', 'if step==1: return 4\n\tif step==2: return 3'),
    ('if kind==1: return 6\n\t\treturn 5', 'if kind!=1: return 6\n\t\treturn 5'),
    ('if step==1 and local: return 2', 'if step==1 or local: return 2')])
seeds.extend([
    ('if word.len==0: return CA_NONE', 'if word.len==0: return 0'),
    ('s: b"inline",edit dst:', 's: b"inlino",edit dst:'),
    ('s: b"mixed",edit dst:', 's: b"mixad",edit dst:'),
    ('s: b"resize",edit dst:', 's: b"resiza",edit dst:'),
    ('s: b"native",edit dst:', 's: b"nativa",edit dst:'),
    ('if col_eq(a: word,b: name.as_slice().take(n)): return tag', 'if col_eq(a: word,b: name.as_slice().take(n)): return tag+1'),
    ('words[18]=layout', 'words[18]=0'),
    ('words[i]=as_u32(COL_PROBE_DESCRIPTOR[i])', 'words[i]=as_u32(COL_PROBE_DESCRIPTOR[0])'),
    ('width>4294967296 or header.len<3', 'width>=4294967296 or header.len<3'),
    ('header[2]=as_u32(width-1)', 'header[2]=as_u32(width-1)+%1'),
    ('return col_probe_text(id: first,edit dst:)', 'return col_probe_text(id: first+1,edit dst:)')])
seeds.extend([
    ('h[1]=4\n\th[6]=as_u64(trace)', 'h[1]=5\n\th[6]=as_u64(trace)'),
    ('let size=key+value+8', 'let size=key+value+9'),
    ('h[1]+=size\n\th[2]+=1', 'h[1]+=size\n\th[2]+=2'),
    ('h[4]+=h[6]', 'h[4]+=0'),
    ('completion==1 and h[3]<65536', 'completion==2 and h[3]<65536'),
    ('else if completion==0:\n\t\th[0]=2', 'else if completion!=0:\n\t\th[0]=2'),
    ('if h[0]==4: h[5]=as_u64(completion)', 'if h[0]==4: h[5]=0'),
    ('if offer and not commit: return true', 'if offer and commit: return true'),
    ('for i in 0..<10: total[i]+=sample[i]', 'for i in 0..<9: total[i]+=sample[i]'),
    ('h[3]<65536:', 'h[3]<=65536:'),
    ('bytes<=65536 and entries<=32', 'bytes<65536 and entries<=32'),
    ('and entries<=32', 'and entries<32'),
    ('if small: return 5', 'if small: return 3'),
    ('if reply: return 4\n\t\treturn 2', 'if reply: return 2\n\t\treturn 2'),
    ('if step==0: return 1\n\tif step==1:\n\t\tif reply', 'if step==0: return 2\n\tif step==1:\n\t\tif reply'),
    ('if reply: return 1\n\treturn 4', 'if reply: return 4\n\treturn 4'),
    ('if state[0]!=0: return 3', 'if state[0]==0: return 3'),
    ('if success: state[1]=state[0]', 'if not success: state[1]=state[0]'),
    ('if state[1]!=0:\n\t\t\tstate[1]=0', 'if state[1]!=0:\n\t\t\tstate[1]=1'),
    ('if state[2]!=0:\n\t\t\tstate[2]=0', 'if state[2]!=0:\n\t\t\tstate[2]=1'),
    ('return success or panicking', 'return success and panicking')])
seeds.extend([
    ('if c==35:\n\t\t\tif arg>=numbers.len', 'if c==36:\n\t\t\tif arg>=numbers.len'),
    ('if numbers[arg]!=0:', 'if numbers[arg]==0:'),
    ('value)!=as_u64(size) or not col_copy', 'value)==as_u64(size) or not col_copy'),
    ('value[0]=gets+ranges', 'value[0]=gets+ranges+1'),
    ('field_puts', 'field_putx'),
    ('first_worker_call', 'first_worker_calx'),
    ('isolated-#-summary', 'isolated-#-summarx'),
    ('isolated-#-schedule', 'isolated-#-schedula'),
    ('before_batch', 'befora_batch'),
    ('between_io', 'between_ix'),
    ('barriers', 'barrierx'),
    ('store_calls', 'store_calxs'),
    ('v[2]=v[1]-v[3]', 'v[2]=v[1]+v[3]'),
    ('v[8]=v[7]-v[6]', 'v[8]=v[7]+v[6]'),
    ('v[3]=v[9]', 'v[3]=0'),
    ('state[2]=state[0]+1', 'state[2]=state[0]+2'),
    ('state[3]=as_u64(ends.len)', 'state[3]=as_u64(ends.len)+1'),
    ('if rank==1: pct=95', 'if rank==1: pct=94'),
    ('if rank==2: pct=99', 'if rank==2: pct=98'),
    ('pct*%as_u64(times.len)-1', 'pct*%as_u64(times.len)-0'),
    ('times[j]==times[i] and j<i', 'times[j]==times[i] and j>i'),
    ('and batch+1==next', 'and batch==next'),
    ('pair[1]=offset+pair[0]', 'pair[1]=offset+1'),
    ('v[3]+=elapsed', 'v[3]+=1'),
    ('v[5]+=1\n\telse if kind==3', 'v[5]+=2\n\telse if kind==3'),
    ('if v[1]<v[3] or v[7]<v[6]', 'if v[1]<v[3] and v[7]<v[6]')])
seeds.extend([
    ('if argc<7: return 1', 'if argc<=7: return 1'),
    ('if layout==CA_NONE: return 2', 'if layout==CA_NONE: return 3'),
    ('if backend==CA_NONE: return 3', 'if backend==CA_NONE: return 2'),
    ('if shape==CA_NONE: return 4', 'if shape==CA_NONE: return 5'),
    ('h.tail_mut(3))!=0: return 5', 'h.tail_mut(3))==0: return 5'),
    ('h[4]=24000', 'h[4]=24001'),
    ('argc==7 and col_eq(a: word,b: b"read")', 'argc==8 and col_eq(a: word,b: b"read")'),
    ('h[6]=4\n\t\t\treturn 0', 'h[6]=3\n\t\t\treturn 0'),
    ('argc<10 or argc>11', 'argc<10 or argc>=11'),
    ('if kind==CA_NONE: return 8', 'if kind==CA_NONE: return 7'),
    ('h[6]==0 and col_eq(a: word,b: b"1")', 'h[6]!=0 and col_eq(a: word,b: b"1")'),
    ('h[6]==0 and col_eq(a: word,b: b"10")', 'h[6]!=0 and col_eq(a: word,b: b"10")'),
    ('if h[8]==0: h[9]=300', 'if h[8]!=0: h[9]=300'),
    ('h[9]<1 or h[9]>300', 'h[9]<1 or h[9]>=300'),
    ('h[8]=50', 'h[8]=51'),
    ('if argc==10:', 'if argc!=10:'),
    ('if i==0:\n\t\t\tif versions[0]', 'if i==1:\n\t\t\tif versions[0]'),
    ('id=as_u32(col_probe_id(index: as_u64(index)', 'id=as_u32(col_probe_id(index: as_u64(index)+1'),
    ('if kind<4 and not col_probe_edit', 'if kind<2 and not col_probe_edit'),
    ('value[j]=versions[at+j]', 'value[j]=versions[at]'),
    ('value[i]=versions[3*id+1+i]', 'value[i]=versions[3*id+1]'),
    ('if i>=2200:', 'if i>2200:'),
    ('state[1]=i-2200', 'state[1]=i-2199'),
    ('else if i>=200:', 'else if i>200:'),
    ('state[1]=i-200', 'state[1]=i-199'),
    ('if h[2]>=as_u64(rows): return 0', 'if h[2]>as_u64(rows): return 0'),
    ('h[3]=as_u64(h[4]%10==0)', 'h[3]=as_u64(h[4]%10==1)'),
    ('if h[2]>as_u64(rows): h[2]=as_u64(rows)', 'if h[2]>as_u64(rows): h[2]=as_u64(rows)-1'),
    ('return argc!=1 or not col_eq', 'return argc==1 or not col_eq'),
    ('if i>=2300 or state.len', 'if i>2300 or state.len'),
    ('if kind==3: return edited==0', 'if kind==3: return edited!=0'),
    ('return edited==expected and identical==0', 'return edited!=expected and identical==0'),
    ('if count>=1000000: return 2', 'if count>1000000: return 2'),
    ('if more: return 5', 'if not more: return 5'),
    ('if now<arrival and more: return 2', 'if now<=arrival and more: return 2'),
    ('let arrival=high+%(al*%bl)', 'let arrival=high+%(al+%bl)'),
    ('return ended-arrival', 'return ended+arrival'),
    ('let first=rows/2-1', 'let first=rows/2'),
    ('if step>=3: h[1]=100', 'if step>3: h[1]=100'),
    ('if rows-first>1000: h[3]=first+1000', 'if rows-first>1000: h[3]=first+1001'),
    ('if state[0]==0 and not same: return 1', 'if state[0]!=0 and not same: return 1'),
    ('if col_u64(src: tokens,at: 0)!=as_u64(rows)', 'if col_u64(src: tokens,at: 0)==as_u64(rows)'),
    ('keys[1]=rows/2', 'keys[1]=rows/3'),
    ('return seq!=0 and seq-1==captured', 'return seq!=0 and seq==captured'),
    ('return seq%10==0', 'return seq%10!=0'),
    ('h[1]+=elapsed', 'h[1]+=1')])
seeds += [('if ah!=0 and bh!=0: return 0','if ah==0 and bh!=0: return 0'),
          ('if cross>4294967295: return 0','if cross>=4294967295: return 0'),
          ('if arrival<high: return 0','if arrival>high: return 0'),
          ('let hi=(seconds>>32)', 'let hi=(seconds>>31)')]
# Compile independent copies of the changed definitions and their callers
# together. Each copy must fail its own named test on the real vectors.
targets=('key key key key read start start start start start start rank declaration digest '
    'cover cover trim trim shape origin paged paged bounds space slice slice slice '
    'job job job job delivery delivery committed committed reclaim reclaim reclaim reclaim cut '
    'credit credit near projection projection origin_edit origin_edit origin_edit page_rules page_rules diff diff diff diff').split()+['ticket']*10+['probe_row']*6+['probe_drive']*3+['probe_counts']*4+['visible']*2+['space_scan']*4+['primary']*4+['decode']*3+['start']*2+['range','range','locator','cut_read','cut_read','locator','cut_read','keys','keys','checked','checked','checked','visit','visit','head','keys','keys','width','width']+['layout']*10+['job_map']*8+['job_load']*5+['job']+['admit']*3+['recover']*12+['recover_stop']*3+['order_wire']+['projection_read']*10+['stage']*12+['primary_range']*3+['identity']*3
targets+=['page_admit']*4+['empty_source']*1+['page_resume']*16
targets+=['limits']*1
targets+=['page_gc']*5+['page_rank']*4+['page_write']*9+['seen']*2+['page_session']*6+['walk']*3
targets+=['gather_slots']*5+['point_position']*3+['point']*14+['point_source']*2+['point_local']*2+['point_payload']*1
targets+=['delta']*4+['effects']*3+['protect']*3+['offer']*4
targets+=['span_keys']*3+['prior']*5+['loaded']*5+['mark_steps']*5+['mark_limits']*6
targets+=['reap']*16+['reap_limits']*6
targets+=['view_index']*4+['notice']*3+['notice_body']*5+['notice_enter']*4+['notice_limits']*7
targets+=['lease']*10+['lease_limits']*10
targets+=['scan']*9+['patch']*4+['reader_limits']*9
targets+=['held_bytes']*2+['run_reuse']*7+['run_sizes']*10+['run_limits']*15
targets+=['run_limits']*2
targets+=['engine_resume']*3+['engine_find']*6+['engine_state']*2+['engine_limits']*21
targets+=['probe_tag']*6+['probe_schema']*2+['probe_demand']*3
targets+=['worker']*9+['worker_limits']*12
targets+=['print']*12+['service']*5+['ranks']*4+['output_limits']*5
targets+=['cli']*16+['versions']*5+['age']*4+['fill']*3+['drive_limits']*18
targets+=['drive_limits']*3+['output_limits']
seeds.append(('h[13]!=0: return 2','h[13]==0: return 2'))
targets.append('origin_tx')
seeds.append(('completed==10: return 11','completed==10: return 12'))
targets.append('origin_tx')
seeds.append(('kind==2 and completed==13','kind==3 and completed==13'))
targets.append('origin_tx')
seeds.append(('kind==3 and completed==14','kind==3 and completed==13'))
targets.append('origin_tx')
seeds.append(('failure!=0: return col_origin_reason(failure:)','failure==0: return col_origin_reason(failure:)'))
targets.append('origin_tx')
seeds.append(('count>h.len-8: return 17','count>=h.len-8: return 17'))
targets.append('project_next')
seeds.append(('cursor[2]=h[8+i]','cursor[2]=h[7+i]'))
targets.append('project_next')
seeds.append(('completed==10: return COL_PROJECT_APPEND','completed==10: return 12'))
targets.append('project_next')
seeds.append(('not overlap and cur[1]<count: cur[1]+=1','not overlap and cur[1]<count: cur[1]+=2'))
targets.append('notice_walk')
seeds.append(('if pass==2 and present','if pass==2 and not present'))
targets.append('notice_walk')
seeds.append(('tracked and anchor and (prior or replacement)','tracked and anchor and (prior and replacement)'))
targets.append('notice_walk')
seeds.append(('return ca_key_same(h:,a:,b:)','return not ca_key_same(h:,a:,b:)'))
targets.append('notice_walk')
seeds.append(('if a[3]==2 and not payload','if a[3]==2 and payload'))
targets.append('refresh')
seeds.append(('if (a[4]<<1)==0 and (b[4]<<1)==0','if (a[4]<<1)!=0 and (b[4]<<1)==0'))
targets.append('refresh')
seeds.append(('if done==1 and hit:','if done==1 and not hit:'))
targets.append('refresh')
seeds.append(('if done!=2 and (plan&8)!=0','if done==2 and (plan&8)!=0'))
targets.append('refresh')
seeds.append(('if slot!=log[0]','if slot==log[0]'))
targets.append('read_next')
seeds.append(('if log[2+i]!=1','if log[2+i]==1'))
targets.append('read_next')
seeds.append(('columns and not present','columns and present'))
targets.append('read_next')
seeds.append(('index[0]>count: return 17','index[0]>=count: return 17'))
targets.append('read_next')
seeds.append(('if state[2]==0: return 0','if state[2]!=0: return 0'))
targets.append('read_next')
seeds.append(('if equal==search','if equal!=search'))
targets.append('run_walk')
seeds.append(('tag==other and kind==peer','tag==other and kind!=peer'))
targets.append('run_walk')
seeds.append(('if used>=want: return 0','if used>want: return 0'))
targets.append('run_walk')
seeds.append(('h[5]>as_u64(h.len-6)','h[5]>=as_u64(h.len-6)'))
targets.append('write_next')
seeds.append(('if consume: return 2','if consume: return 1'))
targets.append('write_next')
seeds.append(('if mode==1 and not deleted','if mode==1 and deleted'))
targets.append('write_next')
seeds.append(('if mode==2: return 6','if mode==2: return 0'))
targets.append('write_next')
seeds.append(('if light: return 4096','if light: return 4097'))
targets.append('write_next')
seeds.append(('if done==1: return 2','if done==1: return 3'))
targets.append('write_next')
seeds.append(('if built==2: return 5','if built==2: return 4'))
targets.append('reclaim_requests')
seeds.append(('if overflow: return 4','if not overflow: return 4'))
targets.append('reclaim_requests')
seeds.append(('if fallback: return 4','if not fallback: return 4'))
targets.append('reclaim_requests')
seeds.append(('if mode==4: return 3','if mode==4: return 2'))
targets.append('mark_requests')
seeds.append(('if retired: return 3','if retired: return 0'))
targets.append('mark_requests')
seeds.append(('a==lower.len and b==upper.len','a!=lower.len and b==upper.len'))
targets.append('mark_requests')
seeds.append(('done==2 or done==4: return 5','done==2 and done==4: return 5'))
targets.append('delta_walk')
seeds.append(('if code==3: return 7','if code==3: return 8'))
targets.append('delta_walk')
seeds.append(('if done==10: return 11','if done==10: return 0'))
targets.append('delta_walk')
seeds.append(('if slot[0]<runs: return 4','if slot[0]<=runs: return 4'))
targets.append('delta_walk')
seeds.append(('if not retry: saved[9]','if retry: saved[9]'))
targets.append('page_submit')
seeds.append(('completed<3 and state[7]!=COL_NONE','completed<3 and state[7]==COL_NONE'))
targets.append('page_submit')
seeds.append(('completed<5: return completed+1','completed<=5: return completed+1'))
targets.append('page_submit')
seeds.append(('(current&5)','(current&4)'))
targets.append('partition')
seeds.append(('mode>2 or handle.len<3','mode>=2 or handle.len<3'))
targets.append('partition')
seeds.append(('if failed or prepared==0','if failed and prepared==0'))
targets.append('partition')
seeds.append(('if prepared==1: return 2','if prepared==1: return 1'))
targets.append('partition')
seeds.append(('if sqlite: return 5','if sqlite: return 6'))
targets.append('probe_resource')
seeds.append(('if completed==2 and measured','if completed==2 and not measured'))
targets.append('probe_resource')
seeds.append(('request.len<2 or not success','request.len<2 and not success'))
targets.append('probe_resource')
seeds.append(('if cursor[2]==4: return 6','if cursor[2]==3: return 6'))
targets.append('probe_lines')
seeds.append(('if due: return 2','if due: return 3'))
targets.append('probe_lines')
seeds.append(('if done==0 and barrier: return 1','if done==0 and barrier: return 2'))
targets.append('probe_script')
seeds.append(('if cursor[0]==count: return 2','if cursor[0]==count: return 3'))
targets.append('probe_script')
seeds.append(('if h[5]<3: return 6','if h[5]<2: return 6'))
targets.append('probe_script')
seeds.append(('src.len!=8 and src.len!=24','src.len!=8 and src.len<24'))
targets.append('origin')
seeds.append(('if src.len-at!=32: return 0','if src.len-at<32: return 0'))
targets.append('paged')
seeds.append(('((index*%width+%i)*%7919)%rows','((index*width+i)*7919)%rows'))
targets.append('id_wrap')
seeds.append(('while l<r:','while l<=r:'))
targets.append('empty_stamps')
assert len(targets)==len(seeds)
for before,_ in seeds: assert src.count(before)==1,before
decls=list(re.finditer(r'^(?:@export_abi\n)?(?:(?:pub )?fn |const |record |sum )(\w+)',src+test,re.M))
blocks={m[1]:(src+test)[m.start():decls[i+1].start() if i+1<len(decls) else None] for i,m in enumerate(decls)}
dependencies={k:set(re.findall(r'\b\w+\b',body))&blocks.keys()-{k} for k,body in blocks.items()}
def variant(i):
    before,after=seeds[i]
    assert src.count(before)==1,before
    changed,=[k for k,v in blocks.items() if before in v and not k.startswith(("test_","col_case_","col_ticket_step"))]
    target='test_col_'+targets[i]
    def reaches(k):
        return k==changed or any(reaches(d) for d in dependencies[k])
    names=set()
    def visit(k):
        if k in names or not reaches(k):return
        names.add(k)
        for d in dependencies[k]: visit(d)
    visit(target)
    assert changed in names,(changed,target)
    renamed={k:f'{k}_seed{i}' for k in names}
    body='\n'.join(v.replace(before,after) for k,v in blocks.items() if k in names)
    return renamed[target],re.sub(r'\b\w+\b',lambda m:renamed.get(m[0],m[0]),body)
for i in range(0,len(seeds),8):
    group=[variant(j) for j in range(i,min(i+8,len(seeds)))]
    mutant=s/f'mutants{i}.lsrk'
    # The unmutated run above tests the whole program. Compile each
    # isolated fault with its transitive helpers and the same inputs.
    body='\n'.join(body for _,body in group)
    pending=set(re.findall(r'\b\w+\b',body))&blocks.keys()
    used=set()
    while pending:
        key=pending.pop()
        used.add(key)
        pending.update(dependencies[key]-used)
    mutant.write_text('\n'.join(v for k,v in blocks.items() if k in used)+'\n'+body)
    log=f'mutants{i}.log'
    run(laser,'test',mutant,'--target=native64',log=log,mutant=True)
    assert set(re.findall(r'FAIL (test_col_\w+):',(s/log).read_text()))=={k for k,_ in group},log
portable_buffers=buffers.check(laser,run,s,cases,literal)
r2=commands[:]
commands.clear()
from adapter.build import setup
root=s/'adapter'
workspace(root)
setup(root)
import skip
exports=skip.instrument(root)
def suite(package,log,*args):
    run('cargo','test','--offline','--locked','--no-fail-fast','-p',package,*args,cwd=root,log=log)
    counts=re.findall(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored;', (s/log).read_text())
    assert counts and any(int(ok) for ok,_ in counts),log
    return dict(passed=sum(int(ok) for ok,_ in counts),ignored=sum(int(skip) for _,skip in counts))
collection=suite('exact-collection','integrated.log')
dependent=suite('exact-collection-host','dependent.log')
# Every named case in these integration modules runs through the
# replacement origin entry points. Count tests from the pinned files.
published={}
output=(s/'integrated.log').read_text()
for stem in 'records order generated held set work mod faults'.split():
    path='tests/origin/'+stem+'.rs'
    code=(rust_tree/'store/collection'/path).read_text()
    names=re.findall(r'#\[test\]\s+fn (\w+)',code)
    assert names and len(names)==code.count('#[test]'),path
    prefix='origin::'+('' if stem=='mod' else stem+'::')
    assert all('test '+prefix+n+' ... ok' in output for n in names),path
    published[path]=len(names)
def file_suite(test,*args):
    return suite('exact-store-file-host',test+'.log','--features','profile-reads','--test',test,*args)
files=file_suite('collection')
probe=file_suite('collection_probe')
marks=file_suite('native_collection','mark_maintenance::')
help_text=run('cargo','run','--offline','--locked','--quiet','-p','exact-store-file-host','--features','profile-reads','--example','collection-probe','--','--help',cwd=root,log='cli.log')
assert help_text.startswith('usage: collection-probe ')
# Run the confirmation case separately so it cannot inflate the pinned totals.
for project,log in [(stock,'stock-confirm.log'),(root,'confirm.log')]:
    extra=project/'store/collection/tests/confirmation.rs'
    assert not extra.exists()
    try:
        shutil.copyfile('oracle/confirmation.rs',extra)
        run('cargo','test','--offline','--locked','-p','exact-collection','--test','confirmation',cwd=project,log=log)
        assert 'test confirm_only_the_recovered_origin_head ... ok' in (s/log).read_text()
    finally:
        extra.unlink(missing_ok=True)
boundary=suite('col-boundary','entries.log','--lib')
skips=skip.verify(root,exports)
import results,indirect
typed=results.verify(stock,root,run)
inside=indirect.verify(root,run)
# An entries.rs hit alone cannot establish adapter coverage. Keep the
# direct binding counts intact and separately identify the pinned paths.
witnesses=skips['witnesses']
pinned={k:v for k,v in witnesses.items() if k not in skips['supplementary'] and v!='main'}
pinned.update(inside)
extra={name:proof['test'] for name,proof in typed.items() if name not in pinned}
assert witnesses['col_origin_confirm']=='confirm_only_the_recovered_origin_head'
extra['col_origin_confirm']=witnesses['col_origin_confirm']
assert witnesses['col_probe_launch']=='main'
assert set(extra)=={'col_change_cut','col_origin_confirm','spans_intersects','writes_forget'},extra
assert exports==pinned.keys()|extra.keys()|{'col_probe_launch'},exports-pinned.keys()
paths=dict(pinned=len(pinned),internal_calls=inside,paired=extra,cli=['col_probe_launch'])

from cases import declarations,inventory
cases_run=declarations(rust_tree,[s/'integrated.log',s/'collection.log',s/'collection_probe.log',s/'native_collection.log'])
assert compiler()==start
evidence=dict(compiler_pin=start,rust_pin=revision('exact3-pin',rust_tree),rustc=rustc,
    host=platform.platform(),base_snapshots=base_matches,coverage=inventory(rust_tree,stock,root),rungs={1:dict(commands=r1,lean=lean),
    2:dict(commands=r2,generated=comparisons,portable_buffers=portable_buffers,wasm_arenas=wasm_arenas,by_case={k:len(v) for k,v in cases.items()},three_arm_tests=int(re.search(r'(\d+)/\d+ passed',parity)[1]),
        writes_tests=int(re.search(r'(\d+)/\d+ passed',(s/'write0.log').read_text())[1]),spans_tests=int(re.search(r'(\d+)/\d+ passed',(s/'span0.log').read_text())[1]),wasm_tests=wasm,vectors=len(vectors.splitlines()),sha256=hashlib.sha256(vectors.encode()).hexdigest(),mutations=len(seeds)+len(span_seeds)+len(wseeds)),
    3:dict(commands=commands,early_returns=skips,adapter_paths=paths,typed_results=typed,boundary=boundary,stock_and_adapter_confirmation=True,origin_cases=published,collection=collection,collection_host=dependent,file_host=files,probe=probe,native_marks=marks,cli_help=True,declared_tests=cases_run,supplement="oracle/extended.json from ./check.sh extended",scope="K collection and probe over typed Rust adapters and host callbacks")})
(s/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
