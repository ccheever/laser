import shutil,json
from replay import lit

def split(s):
    a=s.index('    if consent.mode == ConsentMode::Never',s.index('fn act_send('))
    b=s.index('    let (staged, maybe_meta)',a)
    c=s.index('    let auto_send =',b)
    d=s.index('    let is_tty =',c)
    e=s.index('    let mut should_prompt',d)
    f=s.index('    if let Some(reason) = stage_reason',e)
    return a,b,c,d,e,f

def stage(oracle,s):
    a,b,c,d,e,f=split(s)
    return s[:a]+'''    let gate=k::xcli_feedback_gate(feedback_gate(&consent.mode)).unwrap();
    if gate!=1 {return malformed(policy_message(gate))}
'''+s[b:c]+'''    let auto=env::var("EXACT3_FEEDBACK_AUTO_SEND").unwrap_or_default();
    let tty=std::io::stdin().is_terminal() && std::io::stdout().is_terminal();
    let (should_prompt,stage_reason)=policy(&consent.mode,&auto,token.is_some(),tty,is_agent_sandbox_env(),
        consent.include_surface,staged.payload["tier"].as_u64().unwrap_or(1),staged.secret_matches,staged.high_entropy_hits);
'''+s[f:]+'\n'+(oracle/'adapter/policy.rs').read_text()

def compare(run,w,oracle,capture=False):
    s=(run.tree/'cli/src/ops/feedback/mod.rs').read_text()
    a,b,c,d,e,f=split(s)
    body='''fn original(consent:Consent,token:Option<()>,is_tty:bool,in_sandbox:bool,tier:u64,matches:usize,hits:usize)->(bool,Option<String>){
'''+s[a:b]+s[c:d]+'''    let has_scan_hit=matches>0||hits>0;
    let wants_tier2=tier>=2;
'''+s[e:f]+'''    (should_prompt,stage_reason.map(str::to_owned))
}
'''
    (w/'stage_gate.rs').write_text(body)
    shutil.copy(oracle/'adapter/policy.rs',w/'policy_impl.rs')
    shutil.copy(oracle/'policy_cases.rs',w)
    run.link(w/'policy_cases.rs','policy_cases','-L','.','-lstatic=manual',crates=['serde','contract_syntax','sha2','getrandom'])
    lines=run.run(w/'policy_cases').splitlines()
    messages=[None,None,'feedback is disabled (\x60never\x60)','project consent is \x60local\x60']
    for line in lines:
        _,_,answers=json.loads(line)
        for _,reason in answers:
            if reason not in messages:messages.append(reason)
    assert len(messages)==9
    # Keep exact strings once and pack repeated prompt/reason answers.
    data=[]
    for line in lines:
        m,value,answers=json.loads(line)
        ids=bytes(9 if prompt else messages.index(reason) if reason else 1 for prompt,reason in answers)
        data.append([m,value,ids.hex()])
    out=json.dumps([messages,data],indent=2)+'\n'
    if capture and not (oracle/'policy.json').exists():(oracle/'policy.json').write_text(out)
    assert out==(oracle/'policy.json').read_text()
    return sum(len(v[2])//2 for v in data)

def replay(oracle):
    messages,rows=json.loads((oracle/'policy.json').read_text())
    # Captured message order follows the Rust input traversal.
    ids=[0,1,2,3,7,6,4,5,8,9]
    tests='''
fn xf_policy_test(mode: u32,v,expected: Slice[u8]) -> bool:
    for i in 0..<256:
        let bits=i/16
        let tier=as_u64(i/4%4)
        let actual=xcli_feedback_policy(mode:,auto: v,available: (bits&1)!=0,tty: (bits&2)!=0,sandbox: (bits&4)!=0,allow: (bits&8)!=0,tier:,matches: as_u64(i%4/2),hits: as_u64(i%2))
        if actual!=as_u32(expected[i]): return false
    return true
fn xf_message_test(id: u32,want: Slice[u8]) -> bool:
    var d: FixedArray[u8,128]=fixed_new()
    return xcli_policy_message(id:,edit d: d.as_mut_slice())==as_i64(want.len) and d.as_slice().eq_at(0,want)
'''.replace('    ','\t')
    for i,(mode,text,answers) in enumerate(rows):
        expected=bytes(ids[b] for b in bytes.fromhex(answers))
        tests+=f'pub fn test_xcli_policy_{i}() -> bool:\n\treturn xf_policy_test(mode: {mode},v: {lit(text)},expected: {lit(expected)})\n'
    for i,msg in enumerate(messages):
        if not msg:continue
        tests+=f'pub fn test_xcli_message_{i}() -> bool:\n\treturn xf_message_test(id: {ids[i]},want: {lit(msg)})\n'
    return tests

def mutations(run,batch,body,tests):
    seeds=[
        ('never','if mode==3','if mode==4','policy_21'),
        ('local','if mode==1','if mode==4','policy_7'),
        ('missing provider','if not available','if available','policy_1'),
        ('scan','matches>0 or hits>0','matches>0 and hits>0','policy_2'),
        ('automatic','w: b"true"','w: b"yes"','policy_3'),
        ('prompt','if mode==0:', 'if mode==2:', 'policy_0'),
        ('sandbox','if sandbox:', 'if not sandbox:', 'policy_0'),
        ('surface','tier>=2 and not allow','tier>2 and not allow','policy_14'),
        ('reason','non-TTY','terminal','message_4'),
    ]
    return batch.refuse(run,body,tests,['policy'],seeds,4,'feedback')
