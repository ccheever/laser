import shutil,json
from replay import lit

def stage(oracle,s):
    a=s.index('fn detect_coexisting(')
    b=s.index('fn act_preview(')
    s=s[:a]+(oracle/'adapter/stage.rs').read_text()+'\n'+s[b:]
    return s.replace('let text = serde_json::to_string_pretty(&staged.payload).unwrap_or_default();','let text=stage_pretty(&serde_json::to_vec(&staged.payload).unwrap());')

def compare(run,w,oracle,capture=False):
    import ledger
    src=run.tree/'cli/src/ops/feedback'
    for n in ['redact.rs','identity.rs']:shutil.copy(src/n,w)
    ledger.stage(oracle,src/'session.rs',w/'ad_session.rs')
    s=(src/'mod.rs').read_text()
    a=s.rindex('#[derive',0,s.index('struct StagedEnvelope'))
    b=s.index('#[derive',s.index('struct StagedEnvelope'))
    (w/'staged_decl.rs').write_text(s[a:b])
    (w/'orig_stage.rs').write_text(s[s.index('fn detect_coexisting('):s.index('fn act_preview(')])
    shutil.copy(oracle/'adapter/stage.rs',w/'ad_stage.rs')
    shutil.copy(oracle/'staging_cases.rs',w)
    run.link(w/'staging_cases.rs','staging_cases','-L','.','-lstatic=manual',crates=['serde','contract_syntax','sha2','getrandom'])
    out=run.run(w/'staging_cases',stdin='')
    if capture and not (oracle/'staging.jsonl').exists():(oracle/'staging.jsonl').write_text(out)
    assert out==(oracle/'staging.jsonl').read_text()
    return len(out.splitlines())

def replay(oracle):
    tests='''
fn xf_payload_test(g,expected: Slice[u8],products: u32,full: bool,m,h: u64) -> bool:
    var tmp: FixedArray[u8,4096]=fixed_new()
    var d: FixedArray[u8,4096]=fixed_new()
    var hash: FixedArray[u8,64]=fixed_new()
    var tape: FixedArray[u32,4096]=fixed_new()
    var totals: FixedArray[u64,2]=fixed_new()
    var counts: FixedArray[u64,3]=fixed_new()
    if full:
        if xcli_stage_scan(note: true,s: b"password=sample",matches: 3,hits: 4,edit tmp: tmp.as_mut_slice(),edit d: d.as_mut_slice(),edit totals: totals.as_mut_slice())!=0: return false
        if xcli_stage_scan(note: false,s: b"",matches: 5,hits: 6,edit tmp: tmp.as_mut_slice(),edit d: d.as_mut_slice(),edit totals: totals.as_mut_slice())!=0: return false
    if totals[0]!=m or totals[1]!=h: return false
    counts[0]=9
    counts[1]=7
    counts[2]=2
    let n=xcli_stage_payload(g:,counts: counts.as_slice(),products:,ephemeral: true,edit tmp: tmp.as_mut_slice(),edit tape: tape.as_mut_slice(),edit d: d.as_mut_slice(),edit hash: hash.as_mut_slice())
    if n<=0 or not hash.as_slice().eq_at(0,expected): return false
    return xcli_stage_pretty(s: d.as_slice().take(as_u32(n)),edit tape: tape.as_mut_slice(),edit d: tmp.as_mut_slice())>n
fn xf_agent_test(op: u32,yes: bool,s: Slice[u8],want: Slice[u8],size: i64) -> bool:
    var d: FixedArray[u8,64]=fixed_new()
    return xcli_stage_agent(op:,available: yes,s:,edit d: d.as_mut_slice())==size and d.as_slice().eq_at(0,want)
fn xf_stage_trace(bits: u32,include,ended: bool,expected: Slice[u8],done,mask: u32) -> bool:
    var st: FixedArray[u32,2]=fixed_new()
    st[1]=15
    if xcli_stage_step(op: 1,ok: true,include:,ended:,edit st: st.as_mut_slice())!=0: return false
    var op=xcli_stage_step(op: 0,ok: true,include:,ended:,edit st: st.as_mut_slice())
    for i in 0..<expected.len:
        if op!=as_u32(expected[i]): return false
        op=xcli_stage_step(op:,ok: (bits&(1<<op))!=0,include:,ended:,edit st: st.as_mut_slice())
    return op==done and st[1]==mask
'''.replace('    ','\t')
    for i,g,digest,m,h in map(json.loads,(oracle/'staging.jsonl').read_text().splitlines()):
        mask=int(bool(i&3))+2*int(bool(i&12))
        tests+=f'pub fn test_xcli_stage_{i}() -> bool:\n\treturn xf_payload_test(g: {lit(bytes.fromhex(g))},expected: {lit(digest)},products: {mask},full: {str(i>=16).lower()},m: {m},h: {h})\n'
    for i,(op,yes,s,want) in enumerate([(4,True,'',''),(4,False,'x',None),(4,True,' XÉy\t',' xÉy\t'),
        (5,True,' \u3000\t',None),(5,True,' A B ',' a b '),(6,True,'','human'),(6,False,'','unknown')]):
        size=len(want.encode())+1 if want!=None else 0
        tests+=f'pub fn test_xcli_agent_{i}() -> bool:\n\treturn xf_agent_test(op: {op},yes: {str(yes).lower()},s: {lit(s)},want: {lit(want or "")},size: {size})\n'
    traces=[
        ([],True,False,[1],15,0),([1],True,False,[1,2],16,0),
        ([1,2,4,10,12],True,True,[1,2,3,4,7,9,10,12],14,3),
        ([1,5,11],False,False,[1,3,4,5,7,8,9,10,11,12,13],14,1),
        ([1,13],False,True,[1,3,4,5,6,7,9,10,11,12,13],14,2),
        ([1,2],True,False,[1,2,3,4,5,6,7,8,9,10,11,12,13],14,0)]
    for i,(success,include,ended,ops,done,mask) in enumerate(traces):
        flags=sum(1<<op for op in success)
        tests+=f'pub fn test_xcli_stage_trace_{i}() -> bool:\n\treturn xf_stage_trace(bits: {flags},include: {str(include).lower()},ended: {str(ended).lower()},expected: {lit(bytes(ops))},done: {done},mask: {mask})\n'
    return tests

def mutations(run,batch,body,tests):
    seeds=[
        ('surface','if not include: next=3','if include: next=3','stage_trace_1'),
        ('ended','if op==7 and ended','if op==7 and not ended','stage_trace_2'),
        ('peer','st[1]=st[1]|2','st[1]=st[1]|1','stage_trace_4'),
        ('whitespace','if op==5:\n\t\tlet span', 'if op==4:\n\t\tlet span', 'agent_3'),
        ('agent','c>=65 and c<=90','c>65 and c<=90','agent_4'),
        ('totals','totals[1]+%hits','totals[1]+%matches','stage_16'),
        ('agent key','agent\\x22:', 'other\\x22:', 'stage_0'),
        ('cohort','g.read_u32_le(20)==0','g.read_u32_le(20)!=0','stage_16'),
        ('tier','let surface=g.read_u32_le(60)!=0','let surface=g.read_u32_le(60)==0','stage_2'),
        ('pretty','return base_json_pretty','return base_json','stage_0'),
    ]
    return batch.refuse(run,body,tests,['stage'],seeds,3,'feedback')
