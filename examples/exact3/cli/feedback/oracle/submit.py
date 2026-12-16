import json,shutil
from replay import lit

def stage(oracle,s):
    a=s.index('fn act_send(')
    b=s.index('fn feedback_gate(',a)
    c=s.index('fn policy(',b)
    d=s.index('fn local_label(',c)
    return s[:a]+(oracle/'adapter/submit.rs').read_text()+'\n'+s[b:c]+s[d:]

def compare(run,w,oracle,capture=False):
    src=run.tree/'cli/src/ops/feedback'
    s=(src/'mod.rs').read_text()
    a=s.rindex('#[derive',0,s.index('struct StagedEnvelope'))
    (w/'submit_decl.rs').write_text(s[a:s.index('/// Phase 0')]+s[s.index('fn malformed('):s.index('pub fn run(request:')])
    (w/'orig_submit.rs').write_text(s[s.index('fn act_send('):])
    for f in ['session','identity']:shutil.copy(src/(f+'.rs'),w)
    for f in ['submit','collector','policy','incoming']:
        shutil.copy(oracle/('adapter/'+f+'.rs'),w/('ad_'+f+'.rs'))
    text=(oracle/'adapter/local.rs').read_text()
    (w/'ad_name.rs').write_text(text[text.index('fn staged_name('):text.index('fn staged_file(')])
    shutil.copy(oracle/'submit_cases.rs',w)
    run.link(w/'submit_cases.rs','submit_cases','-L','.','-lstatic=manual',crates=['serde','contract_syntax','sha2','getrandom'])
    out=run.run(w/'submit_cases')
    if capture and not (oracle/'submit.jsonl').exists():(oracle/'submit.jsonl').write_text(out)
    assert out==(oracle/'submit.jsonl').read_text()
    return len(out.splitlines())

def replay(oracle):
    import struct
    tests=r'''
fn xf_submit_trace(remove: bool,trace: Slice[u8]) -> bool:
    var st: FixedArray[u32,3]=fixed_new()
    var op: u32=0
    for i in 0..<trace.len/7:
        let a=i*7
        if as_u32(trace[a])!=op: return false
        op=xcli_submit(remove:,op:,ok: trace[a+1]!=0,code: trace.read_u32_le(a+2),edit st: st.as_mut_slice())
        if op!=as_u32(trace[a+6]): return false
    return xcli_submit(remove:,op:,ok: true,code: 0,edit st: st.as_mut_slice())==0
fn xf_submit_ids(id,g,mask: Slice[u8],n: i64) -> bool:
    var d: FixedArray[u8,8]=fixed_new()
    let first=xcli_receipt_matches(id:,g:,edit drop: d.as_mut_slice().take_mut(mask.len))
    return first==n and (n<0 or d.as_slice().eq_at(0,mask))
'''.replace('    ','\t')
    for remove,mode,answer,trace in map(json.loads,(oracle/'submit.jsonl').read_text().splitlines()):
        g=b''.join(struct.pack('<BBIB',*step) for step in trace)
        tests+=f'pub fn test_xcli_submit_{int(remove)}_{mode}() -> bool:\n\treturn xf_submit_trace(remove: {str(remove).lower()},trace: {lit(g)})\n'
    for i,(id,items,mask,n) in enumerate([('d',['d','x','d'],[1,0,1],1),('d',['D','other'],[0,0],0),
        ('',[],[],0),('',["a",""],[0,1],2),("β",["a","β","β"],[0,1,1],2),
        ('',b'xyz',[0],-2),('',b'\xff'*4,[0],-2),('',b'xx',[],-2)]):
        g=items if isinstance(items,bytes) else b''.join(struct.pack('<I',len(v.encode()))+v.encode() for v in items)
        tests+=f'pub fn test_xcli_receipt_{i}() -> bool:\n\treturn xf_submit_ids(id: {lit(id)},g: {lit(g)},mask: {lit(bytes(mask))},n: {n})\n'
    return tests

def mutations(run,batch,body,tests):
    seeds=[('gate','gate==2: next=36','gate==2: next=37','submit_0_1'),
        ('disk','st[1]=2','st[1]=0','submit_0_35'),
        ('id','op==2: next=39','op==2: next=25','submit_0_30'),
        ('payload','code!=0: next=40','code==0: next=40','submit_0_32'),
        ('stage','code>=4 and','code>4 and','submit_0_10'),
        ('cancel','st[2]=22','st[2]=21','submit_0_7'),
        ('queued','code==429 or','code==428 or','submit_0_16'),
        ('threshold','code>=500','code>500','submit_0_17'),
        ('accepted','code==201','code==204','submit_0_21'),
        ('mask','(code&2)==0','(code&1)==0','submit_0_25'),
        ('seal','if op==14: next=st[2]','if op==14 and ok: next=st[2]','submit_0_19'),
        ('append','op==15: next=33','op==15: next=25','submit_0_37'),
        ('remove','code==204','code==201','submit_1_22'),
        ('receipt','if code!=0: next=17','if code==0: next=17','submit_1_44'),
        ('first','if first==0:', 'if first!=0:', 'receipt_0'),
        ('empty','if g.len-at<4:', 'if g.len-at<=4:', 'receipt_3')]
    return batch.refuse(run,body,tests,['submit'],seeds,4,'feedback')
