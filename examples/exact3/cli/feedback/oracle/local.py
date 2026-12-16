import json,shutil
from replay import lit

def stage(oracle,s):
    a=s.index('    let Some(label) = request',s.index('fn act_cohort('))
    b=s.index('    else {',a)
    s=s[:a]+'''    let Some(label)=local_label(true,request.string("label"))
'''+s[b:]
    s=s.replace('identity::config(3,&raw,&key,label,false)','identity::config(3,&raw,&key,&label,false)')
    s=s[:s.index('fn act_clear(')]+s[s.index('fn note_input('):]
    s=s[:s.index('fn act_audit(')]+s[s.index('fn stage_word('):]
    s=s[:s.index('fn act_preview(')]+s[s.index('fn read_sent_receipts('):]
    return s[:s.index('fn act_stage(')]+s[s.index('fn collector_endpoint('):]+'\n'+(oracle/'adapter/local.rs').read_text()

def compare(run,w,oracle,capture=False):
    src=run.tree/'cli/src/ops/feedback'
    s=(src/'mod.rs').read_text()
    blocks=[('fn act_clear(','fn act_note('),('fn act_audit(','fn detect_coexisting('),
            ('fn act_preview(','fn read_sent_receipts('),('fn act_stage(','fn collector_endpoint(')]
    (w/'original_local.rs').write_text('\n'.join(s[s.index(a):s.index(b)] for a,b in blocks))
    (w/'malformed.rs').write_text(s[s.index('fn malformed('):s.index('pub fn run(request:')])
    (w/'staged_decl.rs').write_text(s[s.rindex('#[derive',0,s.index('struct StagedEnvelope')):s.index('#[derive',s.index('struct StagedEnvelope'))])
    for name in ['session.rs','identity.rs']:shutil.copy(src/name,w)
    shutil.copy(oracle/'adapter/local.rs',w/'ad_local.rs')
    shutil.copy(oracle/'local_cases.rs',w)
    run.link(w/'local_cases.rs','local_cases','-L','.','-lstatic=manual',crates=['serde','contract_syntax','sha2','getrandom'])
    out=run.run(w/'local_cases')
    if capture and not (oracle/'local.jsonl').exists():(oracle/'local.jsonl').write_text(out)
    assert out==(oracle/'local.jsonl').read_text()
    return len(out.splitlines())

def replay(oracle):
    tests=r'''
fn xf_local_trace(action,bad,done: u32,disabled: bool,steps: Slice[u8]) -> bool:
    var st: FixedArray[u32,2]=fixed_new()
    var op=xcli_feedback_step(action:,op: 0,ok: true,disabled:,edit st: st.as_mut_slice())
    for i in 0..<steps.len:
        if op!=as_u32(steps[i]): return false
        op=xcli_feedback_step(action:,op:,ok: op!=bad,disabled:,edit st: st.as_mut_slice())
    return op==done and xcli_feedback_step(action:,op:,ok: true,disabled:,edit st: st.as_mut_slice())==0
fn xf_local_audit(g,c,text,message,title: Slice[u8]) -> bool:
    var d: FixedArray[u8,512]=fixed_new()
    var notice: FixedArray[u8,160]=fixed_new()
    var result: FixedArray[u32,2]=fixed_new()
    var counts: FixedArray[u64,6]=fixed_new()
    for i in 0..<6:
        counts[i]=as_u64(c[i])
    let n=xcli_audit_display(sid: b"s",version: b"1.2-stage",g:,counts: counts.as_slice(),edit d: d.as_mut_slice(),edit notice: notice.as_mut_slice(),edit result: result.as_mut_slice())
    if n!=as_i64(text.len) or not d.as_slice().eq_at(0,text): return false
    if result[0]!=message.len or result[1]!=message.len+title.len: return false
    return notice.as_slice().eq_at(0,message) and notice.as_slice().eq_at(result[0],title)
fn xf_local_file(s,expected: Slice[u8]) -> bool:
    var d: FixedArray[u8,512]=fixed_new()
    var tmp: FixedArray[u8,512]=fixed_new()
    var tape: FixedArray[u32,256]=fixed_new()
    let n=xcli_stage_file(payload: s,hash: b"hash\x22",matches: 8,hits: 9,edit tmp: tmp.as_mut_slice(),edit tape: tape.as_mut_slice(),edit d: d.as_mut_slice())
    return n==as_i64(expected.len) and d.as_slice().eq_at(0,expected)
'''.replace('    ','\t')
    for action,mode,(obj,text,errors,events) in map(json.loads,(oracle/'local.jsonl').read_text().splitlines()):
        steps=[v[0] if isinstance(v,list) else v for v in events]
        if action==20:steps=[8,9] if mode else [8]
        if action==9 and mode==11:steps.append(6)  # rejected before the host receives bytes
        bad=(9 if mode==2 else 8 if mode==0 else 0) if action==20 else (6 if mode==11 else mode if mode in (2,3,5,6,7) else 0)
        disabled=mode==1 and action!=20
        done=10 if disabled and action!=8 else 12 if obj is None else 11
        tests+=f'pub fn test_xcli_local_{action}_{mode}() -> bool:\n\treturn xf_local_trace(action: {action},bad: {bad},done: {done},disabled: {str(disabled).lower()},steps: {lit(bytes(steps))})\n'
        if action==7 and mode in (0,4,14):
            data=obj['data']
            g=bytearray()
            for r in data['receipts']:
                g.append(int(r['explained'])+2*int(r['acked']))
                for k in ['id','description']:
                    s=r[k].encode()
                    g+=len(s).to_bytes(4,'little')+s
            keys='workaroundCount needCount winCount explainedReceipts ackedReceipts unexplainedReceipts'
            c=bytes(data['summary'][k] for k in keys.split())
            message=errors[0]['message'] if errors else ''
            title=errors[0]['fixes'][0]['title'] if errors else ''
            tests+=f'pub fn test_xcli_display_{mode}() -> bool:\n\treturn xf_local_audit(g: {lit(bytes(g))},c: {lit(c)},text: {lit(text)},message: {lit(message)},title: {lit(title)})\n'
        if action==9 and mode in (0,10):
            file=next(e[2] for e in events if isinstance(e,list) and e[0]==6)
            payload=json.dumps(json.loads(file)['payload'],separators=(',',':'),ensure_ascii=False)
            tests+=f'pub fn test_xcli_file_bytes_{mode}() -> bool:\n\treturn xf_local_file(s: {lit(payload)},expected: {lit(file)})\n'
    for i,(cohort,s,expected) in enumerate([(True,' \u3000β\n','β'),(True,' ',None),(False,' x ',' x '),(False,'',''),(True,None,None)]):
        n=-2 if expected is None else len(expected.encode())
        tests+=f'pub fn test_xcli_label_{i}() -> bool:\n\tvar d: FixedArray[u8,12]=fixed_new()\n\treturn xcli_local_label(cohort: {str(cohort).lower()},present: {str(s!=None).lower()},value: {lit(s or "")},edit d: d.as_mut_slice())=={n} and d.as_slice().eq_at(0,{lit(expected or "")})\n'
    for i,(s,want) in enumerate([(None,"session.json"),("s","s.json"),("not valid","invalid sessionId \x60not valid\x60 in feedback payload")]):
        tests+=f'pub fn test_xcli_filename_{i}() -> bool:\n\tvar d: FixedArray[u8,80]=fixed_new()\n\treturn xcli_staged_filename(present: {str(s!=None).lower()},s: {lit(s or "")},edit d: d.as_mut_slice())=={len(want) if i<2 else -len(want)} and d.as_slice().eq_at(0,{lit(want)})\n'
    return tests

def mutations(run,batch,body,tests):
    seeds=[('disabled','disabled and action!=8','disabled and action==8','local_8_1'),
           ('write','action==9: next=6','action==9: next=7','local_9_0'),
           ('seal','op!=7:', 'op!=8:', 'local_9_7'),
           ('remove','if ok: next=9','if not ok: next=9','local_20_1'),
           ('label','if cohort:', 'if not cohort:', 'label_0'),
           ('unsafe','else if xcli_sid(s:):','else if not xcli_sid(s:):','filename_2'),
           ('hidden','let show=g[at]==0','let show=g[at]!=0','display_4'),
           ('notice','if counts[5]!=0:', 'if counts[5]==0:', 'display_4'),
           ('hash','payloadSha256','payloadSHA256','file_bytes_0'),
           ('indent','if tmp[i]==10:', 'if tmp[i]==13:', 'file_bytes_10')]
    return batch.refuse(run,body,tests,['local'],seeds,3,'feedback')
