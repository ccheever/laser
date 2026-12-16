import json,shutil
from replay import lit

def stage(oracle,s):
    a=s.index('fn create_private_temp_body(')
    b=s.index('fn prompt_dev_tty(',a)
    return s[:a]+(oracle/'adapter/transport.rs').read_text()+'\n'+s[b:]

def compare(run,w,oracle,capture=False):
    s=(run.tree/'cli/src/ops/feedback/mod.rs').read_text()
    (w/'orig_transport.rs').write_text(s[s.index('fn create_private_temp_body('):s.index('fn prompt_dev_tty(')])
    for name in ['collector','transport']:
        shutil.copy(oracle/('adapter/'+name+'.rs'),w/('ad_'+name+'.rs'))
    shutil.copy(oracle/'transport_cases.rs',w)
    run.link(w/'transport_cases.rs','transport_cases','-L','.','-lstatic=manual',crates=['serde','contract_syntax','sha2','getrandom'])
    out=run.run(w/'transport_cases')
    if capture and not (oracle/'transport.jsonl').exists():(oracle/'transport.jsonl').write_text(out)
    assert out==(oracle/'transport.jsonl').read_text()
    return len(out.splitlines())

def replay(oracle):
    tests=r'''
fn xf_transport_case(body: bool,mode: u32,steps: Slice[u8],done: u32) -> bool:
    var st: FixedArray[u32,3]=fixed_new()
    var op=xcli_transport(op: 0,body:,ok: true,edit st: st.as_mut_slice())
    for i in 0..<steps.len:
        if op!=as_u32(steps[i]): return false
        op=xcli_transport(op:,body:,ok: op!=mode,edit st: st.as_mut_slice())
    return op==done and xcli_transport(op:,body:,ok: true,edit st: st.as_mut_slice())==0
fn xf_transport_bytes(body: bool,method,args,config: Slice[u8]) -> bool:
    var d: FixedArray[u8,256]=fixed_new()
    var tmp: FixedArray[u8,64]=fixed_new()
    if xcli_body_mode()!=384: return false
    if xcli_body_name(uuid: b"fixed",edit d: d.as_mut_slice())!=20 or not d.as_slice().eq_at(0,b"exact3-fb-fixed.json"): return false
    let n=xcli_feedback_argv(method:,url: b"https://example.invalid/v2/diary",path: b"scratch temp/exact3-fb-fixed.json",body:,edit d: d.as_mut_slice())
    if n!=as_i64(args.len) or not d.as_slice().eq_at(0,args): return false
    let g=b"\x01\x00\x00\x00A\x01\x00\x00\x00v\x02\x00\x00\x00\xce\xb2\x03\x00\x00\x00\x5c\x22x"
    let size=xcli_headers(g:,edit tmp: tmp.as_mut_slice(),edit d: d.as_mut_slice())
    return size==as_i64(config.len) and d.as_slice().eq_at(0,config)
'''.replace('    ','\t')
    for body,mode,(out,events) in map(json.loads,(oracle/'transport.jsonl').read_text().splitlines()):
        steps=[1]+[v[0] for v in events]
        if mode==10:steps.insert(steps.index(7),6)
        done=10 if 'Err' in out and mode!=9 else 9
        tests+=f'pub fn test_xcli_transport_{int(body)}_{mode}() -> bool:\n\treturn xf_transport_case(body: {str(body).lower()},mode: {mode},steps: {lit(bytes(steps))},done: {done})\n'
        if mode==0:
            args=next(v[1] for v in events if v[0]==5)
            config=next(v[1] for v in events if v[0]==6)
            packet='\0'.join(args)
            tests+=f'pub fn test_xcli_child_{int(body)}() -> bool:\n\treturn xf_transport_bytes(body: {str(body).lower()},method: {lit(args[5])},args: {lit(packet)},config: {lit(config)})\n'
    return tests

def mutations(run,batch,body,tests):
    seeds=[
        ('skip temp','op==1 and not body','op==1 and body','transport_0_0'),
        ('cleanup','if body: next=8','if not body: next=8','transport_1_6'),
        ('flush','op>=5 and','op>=4 and','transport_1_4'),
        ('remove','if op==8: next=st[1]','if op==8 and ok: next=st[1]','transport_1_8'),
        ('separator','s: b": "','s: b"  "','child_0'),
        ('filename','exact3-fb-', 'exact2-fb-','child_1'),
        ('mode','return 384','return 385','child_1'),
        ('timeout','--max-time','--max-byte','child_0'),
        ('file','--data-binary','--data-string','child_1')]
    return batch.refuse(run,body,tests,['transport'],seeds,3,'feedback')
