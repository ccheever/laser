import json,shutil
from replay import lit

def stage(oracle,s):
    return s[:s.index('fn act_status(')]+(oracle/'adapter/settings.rs').read_text()+'\n'+s[s.index('fn note_input('):]

def compare(run,w,oracle,capture=False):
    src=run.tree/'cli/src/ops/feedback'
    s=(src/'mod.rs').read_text()
    (w/'orig_settings.rs').write_text(s[s.index('fn act_status('):s.index('fn act_clear(')])
    (w/'malformed.rs').write_text(s[s.index('fn malformed('):s.index('pub fn run(request:')])
    shutil.copy(src/'identity.rs',w)
    for name,start,end in [('policy','fn feedback_gate(','fn policy_message('),('local','fn local_label(','fn staged_name('),('config','pub fn config(','pub fn load_config(')]:
        body=(oracle/('adapter/'+name+'.rs')).read_text()
        (w/('settings_'+name+'.rs')).write_text(body[body.index(start):body.index(end)])
    shutil.copy(oracle/'adapter/settings.rs',w/'ad_settings.rs')
    shutil.copy(oracle/'settings_cases.rs',w)
    run.link(w/'settings_cases.rs','settings_cases','-L','.','-lstatic=manual',crates=['serde','contract_syntax','sha2','getrandom'])
    out=run.run(w/'settings_cases')
    if capture and not (oracle/'settings.jsonl').exists():(oracle/'settings.jsonl').write_text(out)
    assert out==(oracle/'settings.jsonl').read_text()
    return len(out.splitlines())

def replay(oracle):
    tests=r'''
fn xf_settings_test(kind,mode,flags: u32,ops,label,msg,obj: Slice[u8],done: u32) -> bool:
    var st: FixedArray[u32,2]=fixed_new()
    var op=xcli_settings_step(kind:,op: 0,ok: true,edit st: st.as_mut_slice())
    for i in 0..<ops.len:
        if op!=as_u32(ops[i]): return false
        op=xcli_settings_step(kind:,op:,ok: i+1!=ops.len or done==9,edit st: st.as_mut_slice())
    if op!=done or xcli_settings_step(kind:,op:,ok: true,edit st: st.as_mut_slice())!=0: return false
    if done==15: return true
    var d: FixedArray[u8,512]=fixed_new()
    var text: FixedArray[u8,192]=fixed_new()
    var sizes: FixedArray[u32,1]=fixed_new()
    var tag=kind
    if done==14: tag=5
    let n=xcli_settings_result(kind: tag,mode:,flags:,label:,workspace: b"work\x221",endpoint: b"endpoint1",display: b"endpoint2",edit d: d.as_mut_slice(),edit text: text.as_mut_slice(),edit sizes: sizes.as_mut_slice())
    if n<0 or sizes[0]!=msg.len or not text.as_slice().eq_at(0,msg): return false
    if done==14: return n==0
    var tape: FixedArray[u32,512]=fixed_new()
    var tmp: FixedArray[u8,512]=fixed_new()
    let count=base_json(s: d.as_slice().take(as_u32(n)),edit tape: tape.as_mut_slice(),edit dst: tmp.as_mut_slice())
    return count==as_i64(obj.len) and tmp.as_slice().eq_at(0,obj)
'''.replace('    ','\t')
    for kind,mode,bits,(obj,text,findings,events) in map(json.loads,(oracle/'settings.jsonl').read_text().splitlines()):
        ops=[v if isinstance(v,int) else v[0] for v in events]
        if kind==3:ops.insert(0,10)
        done=9 if not findings else 14 if ops==[10] else 15
        if findings:text=findings[0]['message']
        raw=json.dumps(obj,ensure_ascii=False,sort_keys=True,separators=(',',':'))
        label='cohort\nβ' if kind==0 else 'β "' if kind==3 else 'abc123' if kind==4 else ''
        flags=bits&[63,1,2,0,0][kind]
        tests+=f'pub fn test_xcli_settings_{kind}_{mode}_{bits}() -> bool:\n\treturn xf_settings_test(kind: {kind},mode: {mode},flags: {flags},ops: {lit(bytes(ops))},label: {lit(label)},msg: {lit(text)},obj: {lit(raw)},done: {done})\n'
    return tests

def mutations(run,batch,body,tests):
    seeds=[
        ('status','if kind==2: next=13','if kind==2: next=12','settings_2_0_0'),
        ('missing','if op==10: next=14','if op==10: next=15','settings_3_0_0'),
        ('save','op==13: next=9','op==13: next=15','settings_1_0_0'),
        ('reset','kind==4: next=11','kind==4: next=10','settings_4_0_0'),
        ('mode','s: b"Always"', 's: b"Local"', 'settings_1_2_0'),
        ('disclosure','allowSourceDisclosure','allowDisclosure','settings_2_0_2'),
        ('cohort','(flags&4)!=0','(flags&4)==0','settings_0_0_0'),
        ('sandbox','(flags&16)!=0','(flags&16)==0','settings_0_0_16'),
        ('token','(flags&32)!=0','(flags&32)==0','settings_0_0_32'),
        ('endpoint','s: display): return -1','s: endpoint): return -1','settings_0_3_63'),
        ('prefix','saltPrefix','saltSuffix','settings_4_0_3')]
    return batch.refuse(run,body,tests,['settings'],seeds,3,'feedback')
