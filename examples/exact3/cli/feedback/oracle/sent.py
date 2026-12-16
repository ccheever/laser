import json,shutil
from replay import lit

def stage(oracle,s):
    a=s.index('fn read_sent_receipts(')
    b=s.index('fn collector_word(',a)
    return s[:a]+(oracle/'adapter/sent.rs').read_text()+'\n'+s[b:]

def compare(run,w,oracle,capture=False):
    s=(run.tree/'cli/src/ops/feedback/mod.rs').read_text()
    a=s.rindex('#[derive',0,s.index('struct SentReceipt'))
    (w/'sent_decl.rs').write_text(s[a:s.index('/// Phase 0')])
    (w/'orig_sent.rs').write_text(s[s.index('fn read_sent_receipts('):s.index('fn act_stage(')])
    shutil.copy(oracle/'adapter/sent.rs',w/'ad_sent.rs')
    shutil.copy(oracle/'sent_cases.rs',w)
    run.link(w/'sent_cases.rs','sent_cases','-L','.','-lstatic=manual',crates=['serde','contract_syntax','sha2','getrandom'])
    out=run.run(w/'sent_cases')
    if capture and not (oracle/'sent.jsonl').exists():(oracle/'sent.jsonl').write_text(out)
    assert out==(oracle/'sent.jsonl').read_text()
    return len(out.splitlines())

def replay(oracle):
    tests=r'''
fn xf_sent_codec(s,g,pretty: Slice[u8],valid: bool) -> bool:
    var st: FixedArray[u32,135]=fixed_new()
    var text: FixedArray[u8,1024]=fixed_new()
    var cells: FixedArray[u64,5]=fixed_new()
    var d: FixedArray[u8,1024]=fixed_new()
    var at: u32=0
    while true:
        let n=xcli_sent_read(s:,edit st: st.as_mut_slice(),edit text: text.as_mut_slice(),edit cells: cells.as_mut_slice())
        if n<0: return not valid and n== -1
        if n==0: break
        if valid:
            for i in 0..<5:
                let a=as_u32(cells[i])
                let b=as_u32(cells[i]>>32)
                if g.len-at<4 or g.read_u32_le(at)!=b: return false
                at+=4
                if b>g.len-at or not text.as_slice().eq_at(a,g.tail(at).take(b)): return false
                at+=b
    if not valid or at!=g.len: return false
    return xcli_sent_write(g:,edit d: d.as_mut_slice())==as_i64(pretty.len) and d.as_slice().eq_at(0,pretty)
fn xf_sent_trace(editing,missing: bool,bad: u32,ops: Slice[u8],want: u32) -> bool:
    var st: FixedArray[u32,2]=fixed_new()
    var op=xcli_sent_step(op: 0,update: editing,ok: true,missing: false,edit st: st.as_mut_slice())
    for i in 0..<ops.len:
        if op!=as_u32(ops[i]): return false
        op=xcli_sent_step(op:,update: editing,ok: op!=bad,missing: missing and op==1,edit st: st.as_mut_slice())
    return op==want and xcli_sent_step(op:,update: editing,ok: true,missing: false,edit st: st.as_mut_slice())==0
'''.replace('    ','\t')
    for i,edit,mode,s,g,pretty,(result,events) in map(json.loads,(oracle/'sent.jsonl').read_text().splitlines()):
        if i is not None and not edit:
            tests+=f'pub fn test_xcli_sent_{i}() -> bool:\n\treturn xf_sent_codec(s: {lit(s)},g: {lit(bytes.fromhex(g or ""))},pretty: {lit(pretty or "")},valid: {str(g is not None).lower()})\n'
        if i is not None or (edit and mode==2):continue
        calls=[v[0] for v in events]
        ops=[1]
        if mode!=1 and s!=None:ops.append(2)
        if 'edit' in calls:ops.append(3)
        if 'write' in calls:ops.extend([4,5])
        failed=ops[-1] if 'Err' in result else 1 if s==None else 0
        tests+=f'pub fn test_xcli_sent_trace_{int(edit)}_{int(s is None)}_{mode}() -> bool:\n\treturn xf_sent_trace(editing: {str(edit).lower()},missing: {str(s==None and mode!=1).lower()},bad: {failed},ops: {lit(bytes(ops))},want: {7 if "Err" in result else 6})\n'
    return tests

def mutations(run,batch,body,tests):
    seeds=[
        ('required','seen!=31','seen!=30','sent_1'),
        ('unknown','if i==5:', 'if i==6:', 'sent_3'),
        ('duplicate','(seen&(1<<i))!=0','(seen&(1<<i))==0','sent_1'),
        ('extra','or i>=5','or i>=4','sent_4'),
        ('delete key','w: b"deleteToken"','w: b"delete_token"','sent_1'),
        ('time','sentAt\\x22:','sentat\\x22:','sent_2'),
        ('comma','s: b","','s: b";"','sent_2'),
        ('empty','if at!=0 and not xf_put(edit d:,edit p:,s: b"\\n")','if at==0 and not xf_put(edit d:,edit p:,s: b"\\n")','sent_0'),
        ('read','and missing: next=3','and not missing: next=3','sent_trace_1_1_0'),
        ('edit','if not update and','if update and','sent_trace_1_0_3'),
        ('write','op!=0 and not ok','op!=5 and not ok','sent_trace_1_0_4')]
    return batch.refuse(run,body,tests,['sent'],seeds,3,'feedback')
