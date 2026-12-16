import json,shutil
from replay import lit

def compare(run,w,oracle,capture=False):
    import ledger
    original=run.tree/'cli/src/ops/feedback/session.rs'
    # Pin the clock for this additional differential, leaving both
    # real clocks in the unmodified integration and ledger cases.
    ledger.stage(oracle,original,w/'ad_session.rs')
    shutil.copy(original,w)
    for p in (w/'session.rs',w/'ad_session.rs'):
        s=p.read_text()
        a=s.index('pub fn now_epoch_secs()')
        b=s.index('pub fn now_rfc3339()',a)
        p.write_text(s[:a]+'pub fn now_epoch_secs()->u64{946684800}\n'+s[b:])
    shutil.copy(oracle/'lifecycle_cases.rs',w)
    run.link(w/'lifecycle_cases.rs','lifecycle_cases','-L','.','-lstatic=manual',crates=['serde','contract_syntax','sha2','getrandom'])
    out=run.run(w/'lifecycle_cases')
    if capture and not (oracle/'lifecycle.jsonl').exists():(oracle/'lifecycle.jsonl').write_text(out)
    assert out==(oracle/'lifecycle.jsonl').read_text()
    return len(out.splitlines())

def replay(oracle):
    tests='''
fn xf_life_trace(sid,run: Slice[u8],has_sid,has_run: bool,scenario: u32,want_mint,want_run,want_write,want_remove: bool) -> bool:
    var st: FixedArray[u32,4]=fixed_new()
    var stamp: FixedArray[u8,40]=fixed_new()
    var id: FixedArray[u8,64]=fixed_new()
    var n: u32=0
    var op: u32=0
    var wrote=false
    var removed=false
    var minted=false
    for pass in 0..<2:
        op=0
        st[0]=0
        let seal=pass==1
        for i in 0..<12:
            var text: FixedArray[u8,80]=fixed_new()
            var p: u32=0
            var ok=true
            if op==1:
                ok=has_sid
                if not xf_put(edit d: text.as_mut_slice(),edit p:,s: sid): return false
                if not xf_put(edit d: id.as_mut_slice(),edit p: n,s: sid): return false
            if op==2:
                minted=true
                n=0
                if not xf_put(edit d: id.as_mut_slice(),edit p: n,s: b"minted"): return false
            if op==3:
                ok=has_run
                if not xf_put(edit d: text.as_mut_slice(),edit p:,s: run): return false
            if op==5: ok=scenario!=1 and (not seal or scenario!=5)
            if op==6: ok=has_sid
            if op==7:
                wrote=true
                ok=scenario!=2
            if op==8:
                ok=wrote or scenario==3 or scenario==4 or scenario==6
                if scenario==6:
                    if n==3:
                        if not xf_put(edit d: text.as_mut_slice(),edit p:,s: b"ABC"): return false
                    else:
                        if not xf_put(edit d: text.as_mut_slice(),edit p:,s: b"MINTED"): return false
                else if scenario==3:
                    if not xf_put(edit d: text.as_mut_slice(),edit p:,s: b"other"): return false
                else:
                    if scenario==4 and not xf_put(edit d: text.as_mut_slice(),edit p:,s: b" "): return false
                    if not xf_put(edit d: text.as_mut_slice(),edit p:,s: id.as_slice().take(n)): return false
            if op==9: removed=true
            op=xcli_lifecycle(op:,seal:,ok:,now: 946684800,s: text.as_slice().take(p),sid: id.as_slice().take(n),edit state: st.as_mut_slice(),edit stamp: stamp.as_mut_slice())
            if op==0: return false
            if op>=10: break
        if minted!=want_mint or wrote!=want_write: return false
        if not seal and (st[2]==1)!=want_run: return false
        if scenario==1 or (scenario==2 and not has_sid): return op==11 and not seal
        if op!=10 and not (seal and scenario==5 and op==11): return false
        if st[3]!=20 or not stamp.as_slice().eq_at(0,b"2000-01-01T00:00:00Z"): return false
    return removed==want_remove

fn xf_file_trace(atomic: bool,fault: u32,calls: Slice[u8],want: u32) -> bool:
    var st: FixedArray[u32,3]=fixed_new()
    var op=xcli_file_step(op: 0,atomic:,ok: true,edit state: st.as_mut_slice())
    for i in 0..<calls.len:
        if op!=as_u32(calls[i]): return false
        op=xcli_file_step(op:,atomic:,ok: op!=fault,edit state: st.as_mut_slice())
    return op==want
'''.replace('    ','\t')
    for i,(sid,run,scenario,result) in enumerate(map(json.loads,(oracle/'lifecycle.jsonl').read_text().splitlines())):
        ok=isinstance(result,list)
        meta=json.loads(result[0]) if ok else {}
        mint=meta.get('sessionId','minted' if sid!='abc' else 'abc')=='minted'
        keep='runId' in meta if ok else bool((run or '').strip())
        write=result[1] is not None if ok else scenario==2 and sid is None
        remove=ok and result[5] is None and (scenario==4 or (write and scenario not in (3,5)))
        args=f'sid: {lit(sid or "")},run: {lit(run or "")},has_sid: {sid is not None},has_run: {run is not None},scenario: {scenario},want_mint: {mint},want_run: {keep},want_write: {write},want_remove: {remove}'
        tests+=f'pub fn test_xcli_life_{i}() -> bool:\n\treturn xf_life_trace({args.replace("True","true").replace("False","false")})\n'
    # Include unsuccessful open, write, flush, callback and rename.
    traces=[(False,0,[1,2,3,4,5],12),(False,1,[1],13),(False,2,[1,2],13),
            (False,3,[1,2,3],13),(False,4,[1,2,3,4,5],13),(False,5,[1,2,3,4,5],12),
            (True,0,[1,6,7,8,9,10],12),(True,1,[1],13),(True,6,[1,6,11],13),
            (True,7,[1,6,7,9,11],13),(True,8,[1,6,7,8,9,11],13),(True,10,[1,6,7,8,9,10,11],13)]
    for i,(atomic,fail,calls,want) in enumerate(traces):
        tests+=f'pub fn test_xcli_lock_{i}() -> bool:\n\treturn xf_file_trace(atomic: {str(atomic).lower()},fault: {fail},calls: {lit(bytes(calls))},want: {want})\n'
    return tests

def mutations(run,batch,body,tests):
    seeds=[
        ('override','if ok and xcli_sid', 'if ok and not xcli_sid','life_21'),
        ('whitespace','if as_u32(span)!=as_u32(span>>32)','if as_u32(span)==as_u32(span>>32)','life_7'),
        ('save','if not ok: next=11\n\t\telse if seal','if ok: next=11\n\t\telse if seal','life_1'),
        ('pointer','if ok: next=10','if not ok: next=10','life_0'),
        ('seal','w: sid): next=9','w: sid): next=10','life_4'),
        ('case','if xf_exact(s:', 'if xf_equal(s:', 'life_6'),
        ('callback','if not ok: state[2]=1','if ok: state[2]=1','lock_4'),
        ('sync','else if op==7 or op==8','else if op==7 or op==6','lock_10'),
        ('rename','if ok: next=12','if not ok: next=12','lock_11'),
    ]
    return batch.refuse(run,body,tests,['lifecycle'],seeds,3,'feedback')
