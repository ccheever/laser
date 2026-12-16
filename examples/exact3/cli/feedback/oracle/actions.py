import json,shutil,struct
from replay import lit

def stage(oracle,original,output,work=None):
    s=original.read_text()
    a=s.index('/// Phase 0')
    b=s.index('fn malformed(')
    c=s.index('pub fn run(request:')
    d=s.index('fn act_status(')
    adapter=(oracle/'adapter/actions.rs').read_text()
    if work:
        (work/'action.rs').write_text(s[a:b]+s[c:d])
        (work/'ad_action.rs').write_text(adapter)
    else:
        # Retain the public Rust types and the CLI diagnostic projection.
        # No original handlers, staging, transport or receipt code survives.
        header=s[:a].replace('const DEFAULT_ENDPOINT: &str = "https://diaries.snapback.dev";','')
        parts=[header,s[b:c],adapter]
        for name in ['settings','notes','stage','sent','collector','transport',
                     'prompt','submit','policy','local','incoming','results']:
            part=(oracle/'adapter'/(name+'.rs')).read_text()
            if name=='policy':part=part[:part.index('fn policy(')]
            parts.append(part)
        output.write_text('\n'.join(parts))

def compare(run,w,oracle,capture=False):
    stage(oracle,run.tree/'cli/src/ops/feedback/mod.rs',None,w)
    shutil.copy(oracle/'action_cases.rs',w)
    run.link(w/'action_cases.rs','action_cases','-L','.','-lstatic=manual',crates=['serde','contract_syntax','sha2','getrandom'])
    out=run.run(w/'action_cases')
    if capture and not (oracle/'action.jsonl').exists():(oracle/'action.jsonl').write_text(out)
    assert out==(oracle/'action.jsonl').read_text()
    return dict(actions=50,exits=4096)

def packet(values):
    return b''.join(struct.pack('<I',len(s))+s for s in map(str.encode,values))

def replay(oracle):
    tests='''
fn xf_action(has: bool,s: Slice[u8],flag: bool,want: i64,message: Slice[u8]) -> bool:
    var d: FixedArray[u8,512]=fixed_new()
    let id=xcli_feedback(has:,target: s,surface: flag,edit d: d.as_mut_slice())
    return id==want and d.as_slice().eq_at(0,message)
fn xf_trace(case_id: u32,verb: Slice[u8],failed: bool,g,calls,want: Slice[u8]) -> bool:
    var st: FixedArray[u32,1]=fixed_new()
    var d: FixedArray[u8,256]=fixed_new()
    var op=xcli_record_cli_exit(op: 0,yes: false,verb:,edit st: st.as_mut_slice())
    var i: u32=0
    for j in 0..<7:
        if op==7: return i==calls.len
        if op==0: return false
        if op!=3 and op!=4:
            if i==calls.len or calls[i]!=as_u8(op): return false
            i+=1
        if op==6:
            let n=xcli_exit_codes(failed:,g:,edit d: d.as_mut_slice())
            if n!=as_i64(want.len) or not d.as_slice().eq_at(0,want): return false
        var yes=(case_id&(1<<(op-1)))!=0
        if op>=5: yes=not yes
        op=xcli_record_cli_exit(op:,yes:,verb: b"",edit st: st.as_mut_slice())
    return false
'''.replace('    ','\t')
    for i,row in enumerate(map(json.loads,(oracle/'action.jsonl').read_text().splitlines())):
        if row[0]=='action':
            _,name,flag,id=row
            text=''
            if isinstance(id,str):text,id=id,-len(id.encode())
            expr=f'xf_action(has: {str(name is not None).lower()},s: {lit(name or "")},flag: {str(flag).lower()},want: {id},message: {lit(text)})'
        else:
            _,case,verb,exit,values,trace=row
            calls=bytes({'consent':1,'disabled':2,'resolve':5,'append':6}[v if isinstance(v,str) else v[0]] for v in trace)
            codes=packet(trace[-1][2]['error_codes']) if 6 in calls else b''
            expr=f'xf_trace(case_id: {case},verb: {lit(verb)},failed: {str(bool(exit)).lower()},g: {lit(packet(values))},calls: {lit(calls)},want: {lit(codes)})'
        tests+=f'pub fn test_xcli_action_{i}() -> bool:\n\treturn {expr}\n'
    return tests

def mutations(run,batch,body,tests):
    seeds=[
        ('default','if not has: return 1','if not has: return 2','action_23'),
        ('include surface','if surface and target.len','if not surface and target.len','action_39'),
        ('unknown','unknown feedback action','incorrect action','action_20'),
        ('skip','verb.len==4','verb.len==5','action_54'),
        ('consent','if not yes: st[0]=op+1','if yes: st[0]=op+1','action_51'),
        ('session','if yes: st[0]=5','if yes: st[0]=7','action_58'),
        ('period','if c==46','if c==45','action_59'),
        ('dedup','p-prev!=end-i','p-prev==end-i','action_59'),
        ('uncoded','UNCODED','UNKNOWN','action_62'),
    ]
    return batch.refuse(run,body,tests,['actions'],seeds,4,'feedback')
