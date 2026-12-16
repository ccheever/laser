import shutil,json
from replay import lit

def stage(oracle,original,output):
    s=original.read_text()
    for a,b in [('pub fn format_utc_rfc3339','pub fn now_epoch_secs'),
                ('pub fn is_safe_session_id','pub fn load_session_meta'),
                ('pub fn resolve_or_create_active_session','pub fn read_jsonl'),
                ('fn parse_seq_id','pub fn append_ack')]:
        s=s[:s.index(a)]+s[s.index(b):]
    s=s[:s.index('fn parse_git_status_porcelain_z(')]
    output.write_text(s+'\n'+(oracle/'adapter/ledger.rs').read_text()+'\n'+(oracle/'adapter/audit.rs').read_text()+'\n'+(oracle/'adapter/changed.rs').read_text()+'\n'+(oracle/'adapter/lifecycle.rs').read_text()+'\n'+(oracle/'adapter/atomic.rs').read_text())

def compare(run,w,oracle,capture=False):
    original=run.tree/'cli/src/ops/feedback/session.rs'
    shutil.copy(original,w)
    shutil.copy(original.parent/'identity.rs',w)
    stage(oracle,original,w/'ad_session.rs')
    shutil.copy(oracle/'ledger_cases.rs',w)
    run.link(w/'ledger_cases.rs','ledger_cases','-L','.','-lstatic=manual',crates=['serde','contract_syntax','sha2','getrandom'])
    out=run.run(w/'ledger_cases')
    if capture and not (oracle/'ledger.jsonl').exists():(oracle/'ledger.jsonl').write_text(out)
    assert out==(oracle/'ledger.jsonl').read_text()
    return len(out.splitlines())

def replay(oracle):
    tests='''
fn xf_date(t: u64,w: Slice[u8]) -> bool:
    var d: FixedArray[u8,40]=fixed_new()
    let n=xcli_utc(epoch: t,edit d: d.as_mut_slice())
    return n==as_i64(w.len) and d.as_slice().eq_at(0,w)
fn xf_rows(note: bool,n,step: u32,stored,first: Slice[u8],ok: bool,seq,removed,id: Slice[u8]) -> bool:
    var ids: FixedArray[u64,600]=fixed_new()
    var flags: FixedArray[u8,601]=fixed_new()
    var drop: FixedArray[u8,601]=fixed_new()
    var num: FixedArray[u8,20]=fixed_new()
    var text: FixedArray[u8,22]=fixed_new()
    var mode: u32=1
    if note: mode=2
    ids[0]=xcli_seq(s: first,mode:)
    for i in 0..<n:
        if i>0: ids[i]=as_u64(i)
        if step!=0 and i%step==0: flags[i]=1
    if ok: flags[n]=1
    let value=xcli_seq(s: stored,mode: 0)
    let size=xcli_ledger(note:,stored: value,ids: ids.as_slice().take(n),success: flags.as_slice().take(n+1),edit remove: drop.as_mut_slice(),edit seq: num.as_mut_slice(),edit d: text.as_mut_slice())
    if size<0 or as_u32(size)/256!=seq.len or not num.as_slice().eq_at(0,seq): return false
    if id.len>0 and (as_u32(size)%256!=id.len or not text.as_slice().eq_at(0,id)): return false
    return drop.as_slice().eq_at(0,removed)
fn xf_resolution(explicit,sealed: bool,last: u64,want: u32) -> bool:
    var st: FixedArray[u32,3]=fixed_new()
    var name: FixedArray[u8,64]=fixed_new()
    if xcli_resume(op: 0,ok: true,sealed: false,now: 0,last: 0,s: b"",edit state: st.as_mut_slice(),edit name: name.as_mut_slice())!=1: return false
    var op=xcli_resume(op: 1,ok: explicit,sealed: false,now: 0,last: 0,s: b"testing",edit state: st.as_mut_slice(),edit name: name.as_mut_slice())
    if op==2: op=xcli_resume(op: 2,ok: true,sealed: false,now: 0,last: 0,s: b" testing ",edit state: st.as_mut_slice(),edit name: name.as_mut_slice())
    if op!=3 or st[2]!=7 or not name.as_slice().eq_at(0,b"testing"): return false
    return xcli_resume(op:,ok: true,sealed:,now: 1700000000,last:,s: b"",edit state: st.as_mut_slice(),edit name: name.as_mut_slice())==want
'''.replace('    ','\t')
    for i,row in enumerate(map(json.loads,(oracle/'ledger.jsonl').read_text().splitlines())):
        kind,*v=row
        if kind=='utc':expr=f'xf_date(t: {v[0]},w: {lit(v[1])})'
        if kind=='safe':expr=f'xcli_sid(s: {lit(v[0])})=={str(v[1]).lower()}'
        if kind=='resume':
            e,sealed,last,new,same=v
            expr=f'xf_resolution(explicit: {str(e).lower()},sealed: {str(sealed).lower()},last: {last},want: {5 if new else 6 if same else 4})'
        if kind in ('ledger','note'):
            if kind=='note':
                n,step,stored,first,ok,seq,gone,id=1,0,'',v[0],False,'',[],v[1]
            else:n,step,stored,first,ok,seq,gone,id=v
            removed=bytes(int(x in gone) for x in range(n+1))
            expr=f'xf_rows(note: {str(kind=="note").lower()},n: {n},step: {step},stored: {lit(stored)},first: {lit(first)},ok: {str(ok).lower()},seq: {lit(seq)},removed: {lit(removed)},id: {lit("" if n in gone else id)})'
        tests+=f'pub fn test_xcli_ledger_{i}() -> bool:\n\treturn {expr}\n'
    return tests

def mutations(run,batch,body,tests):
    seeds=[
        ('utc','epoch/86400+719468','epoch/86400+719469','ledger_0'),
        ('hour','epoch/3600%24','epoch/3601%24','ledger_5'),
        ('id','s.len>64','s.len>=64','ledger_34'),
        ('prefix','b"n-"): return 0','b"r-"): return 0','ledger_50'),
        ('plus','s[a]==43','s[a]==42','ledger_38'),
        ('limit','left>500','left>501','ledger_45'),
        ('evict','success[i]!=0','success[i]==0','ledger_47'),
        ('next','top+%1,width: 3','top+%2,width: 3','ledger_36'),
        ('seal','ok and not sealed','ok and sealed','ledger_61'),
        ('gap','now-last<=14400','now-last>=14400','ledger_59'),
        ('pointer','last==0','last==1','ledger_58'),
    ]
    return batch.refuse(run,body,tests,['ledger'],seeds,4,'feedback')
