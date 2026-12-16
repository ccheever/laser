import json,shutil
from replay import lit

def stage(oracle,s):
    return s+'\n'+(oracle/'adapter/incoming.rs').read_text()

def compare(run,w,oracle,capture=False):
    s=(run.tree/'cli/src/ops/feedback/mod.rs').read_text()
    a=s.rindex('#[derive',0,s.index('struct StagedEnvelope'))
    (w/'staged_decl.rs').write_text(s[a:s.index('#[derive',s.index('struct StagedEnvelope'))])
    shutil.copy(oracle/'adapter/incoming.rs',w/'ad_incoming.rs')
    shutil.copy(oracle/'incoming_cases.rs',w)
    run.link(w/'incoming_cases.rs','incoming_cases','-L','.','-lstatic=manual',crates=['serde','contract_syntax','sha2','getrandom'])
    out=run.run(w/'incoming_cases')
    if capture and not (oracle/'incoming.jsonl').exists():(oracle/'incoming.jsonl').write_text(out)
    assert out==(oracle/'incoming.jsonl').read_text()
    return len(out.splitlines())

def replay(oracle):
    tests=r'''
fn xf_input_span(s: Slice[u8],slot: u64,want: Slice[u8]) -> bool:
    return as_u32(slot>>32)==want.len and s.eq_at(as_u32(slot),want)
fn xf_input_case(s,a,b: Slice[u8],reply: bool,want: i64,m,h: u64) -> bool:
    var text: FixedArray[u8,256]=fixed_new()
    var slots: FixedArray[u64,4]=fixed_new()
    let n=xcli_incoming(reply:,s:,edit text: text.as_mut_slice(),edit slots: slots.as_mut_slice())
    if n!=want: return false
    if n<0: return true
    if not reply:
        if slots[1]!=m or slots[2]!=h: return false
        return xf_input_span(s:,slot: slots[0],want: a) and xf_input_span(s: text.as_slice(),slot: slots[3],want: b)
    if (as_u32(n)&1)!=0 and not xf_input_span(s: text.as_slice(),slot: slots[0],want: a): return false
    return (as_u32(n)&2)==0 or xf_input_span(s: text.as_slice(),slot: slots[1],want: b)
'''.replace('    ','\t')
    ids=[0,0]
    for reply,s,r,payload in map(json.loads,(oracle/'incoming.jsonl').read_text().splitlines()):
        a=b=''
        m=h=0
        mask=-1
        if 'Ok' in r:
            if reply:
                mask,v=r['Ok']
                a,b=v['id'] or '',v['deleteToken'] or ''
            else:
                v=r['Ok']
                assert json.loads(payload)==v['payload']
                mask=15
                a,b=payload,v['payloadSha256']
                m,h=v['secretMatches'],v['highEntropyHits']
        tests+=f'pub fn test_xcli_incoming_{int(reply)}_{ids[reply]}() -> bool:\n\treturn xf_input_case(s: {lit(s)},a: {lit(a)},b: {lit(b)},reply: {str(reply).lower()},want: {mask},m: {m},h: {h})\n'
        ids[reply]+=1
    return tests

def mutations(run,batch,body,tests):
    seeds=[
        ('required','seen!=15','seen!=14','incoming_0_0'),
        ('extra','if pos>=4:', 'if pos>=3:', 'incoming_0_22'),
        ('unknown','i==4 and not reply', 'i==4 and reply','incoming_0_41'),
        ('nested','t==2 or t==4','t==2 or t==3','incoming_0_0'),
        ('type','if tag!=9:', 'if tag!=10:', 'incoming_0_25'),
        ('duplicate','else if (seen&bit)!=0:', 'else if false:', 'incoming_0_34'),
        ('last value','seen=seen&(~bit)','seen=seen|bit','incoming_1_17'),
        ('reply','w: b"deleteToken"', 'w: b"deleteTokenX"', 'incoming_1_1'),
        ('trailing','if base_pull(s:,edit state: st.as_mut_slice())!=0: return -1\n\t\treturn 0','if false: return -1\n\t\treturn 0','incoming_1_15')]
    return batch.refuse(run,body,tests,['incoming'],seeds,3,'feedback')
