import shutil,json
from replay import lit

def cases():
    meta=dict(sessionId="a",runId="",startedAt="π",startedEpoch=0,lastActivityEpoch=2**64-1,
              endedAt="z",endedEpoch=2**63,sealed=True,cohortProjectId="c",baseGitHead="h")
    cmd=dict(id="r-001",ts="",epoch=1,source="cli",component="exact3",verb="check",
             target='a\t"b',exit=-2**31,ms=0,errorCodes=["","κ","a\u0000b","c\\d"])
    note=dict(id="n-002",ts="t",component="c",kind="rough",area="",capability="logging",
              status="ok",errorCode="a",seam="s",receiptRef="r-001",costMin=2**32-1,
              summary="say\nhello",detail=dict(expected="x",observed="",workaround=".",detail="b"),
              secretMatches=2,highEntropyHits=1)
    ack=dict(ts="",receiptId="r",reason="done",secretMatches=1,highEntropyHits=2)
    def emit(o):return json.dumps(o,separators=(',',':'))
    for i,row in enumerate([meta,cmd,note,ack]):
        yield i,emit(row)
    yield 0,emit(dict(sessionId="",startedAt="x",startedEpoch=0,lastActivityEpoch=1))
    yield 1,emit({k:v for k,v in cmd.items() if k not in ('errorCodes','target')})
    yield 2,emit(dict(id="",ts="",component="",kind="",summary=""))
    yield 3,emit(dict(ts="",receiptId="",reason=""))
    for i,row in enumerate([meta,cmd,note,ack]):
        yield i,emit(list(row.values()))
        yield i,emit(list(row.values())+[None])
        yield i,emit(dict(reversed(list(row.items()))))
        yield i,emit(dict(row,ignored=[{},{"deep":[0]}]))
        yield i,emit(row)[:-1]+',"'+next(iter(row))+'":"again"}'
        yield i,emit(row)[:-1]+',"x":1e900}'
        yield i,'{}'
        yield i,emit(row)+'x'
        yield i,'null'
        for k,v in row.items():
            yield i,emit({**row,k:None})
            yield i,emit({a:b for a,b in row.items() if a!=k})
    for v in [0,2**31-1,-2**31-1,2**31,2.5,True,"1"]:
        yield 1,emit(dict(cmd,exit=v))
    for v in [1,2**64,-1,1.0,False]:
        yield 1,emit(dict(cmd,ms=v))
    for v in [[],[""],[1],["a",None],True]:
        yield 1,emit(dict(cmd,errorCodes=v))
    for v in [0,-1,2**32,2.0]:
        yield 2,emit(dict(note,costMin=v))
    for v in [{},[],[None,"z"],["x","y","z","d","bad"],{"expected":0},{"extra":[]},{"detail":""}]:
        yield 2,emit(dict(note,detail=v))
    yield 2,emit(note).replace('"expected":"x"','"expected":"","expected":"x"')

def compare(run,w,oracle,capture=False):
    import ledger
    original=run.tree/'cli/src/ops/feedback/session.rs'
    shutil.copy(original,w)
    shutil.copy(original.parent/'identity.rs',w)
    ledger.stage(oracle,original,w/'ad_session.rs')
    shutil.copy(oracle/'wire_cases.rs',w)
    (w/'wire_input.jsonl').write_text(''.join(json.dumps(r)+'\n' for r in cases()))
    run.link(w/'wire_cases.rs','wire_cases','-L','.','-lstatic=manual',crates=['serde','contract_syntax','sha2','getrandom'])
    out=run.run(w/'wire_cases')
    if capture and not (oracle/'wire.jsonl').exists():(oracle/'wire.jsonl').write_text(out)
    assert out==(oracle/'wire.jsonl').read_text()
    return len(out.splitlines())

def replay(oracle):
    tests='''
fn xf_record_test(kind: u32,s,want: Slice[u8]) -> bool:
    var text: FixedArray[u8,1024]=fixed_new()
    var d: FixedArray[u8,1024]=fixed_new()
    var cells: FixedArray[u64,20]=fixed_new()
    let n=xcli_read_record(kind:,s:,edit text: text.as_mut_slice(),edit cells: cells.as_mut_slice())
    if want.len==0: return n== -1
    if n<0: return false
    let size=xcli_write_record(kind:,text: text.as_slice().take(as_u32(n)),cells: cells.as_slice(),edit d: d.as_mut_slice())
    return size==as_i64(want.len) and d.as_slice().eq_at(0,want)
'''.replace('    ','\t')
    for i,((kind,s),expected) in enumerate(zip(cases(),map(json.loads,(oracle/'wire.jsonl').read_text().splitlines()))):
        tests+=f'pub fn test_xcli_wire_{i}() -> bool:\n\treturn xf_record_test(kind: {kind},s: {lit(s)},want: {lit(expected or "")})\n'
    return tests

def mutations(run,batch,body,tests):
    seeds=[
        ('signed','value<0xffffffff80000000: return -1','value<=0xffffffff80000000: return -1','wire_1'),
        ('cost','value>4294967295): return -1','value>=4294967295): return -1','wire_2'),
        ('required','xf_wire_type(kind:,i:)<=3','xf_wire_type(kind:,i:)<=6','wire_4'),
        ('details','field=13','field=14','wire_2'),
        ('codes','p+=4+as_u32(n)','p+=3+as_u32(n)','wire_1'),
        ('quote','if kind==0 and not xf_put(edit d:,edit p:,s: b" "):','if kind==1 and not xf_put(edit d:,edit p:,s: b" "):','wire_0'),
        ('defaults','if t>=7: continue','if t>=6: continue','wire_4'),
        ('negative','magnitude=0-%value','magnitude=1-%value','wire_1'),
        ('key','w: b"baseGitHead"', 'w: b"baseGitRef"','wire_0'),
        ('new line',r'if kind!=0 and not xf_put(edit d:,edit p:,s: b"\n")',r'if kind==0 and not xf_put(edit d:,edit p:,s: b"\n")','wire_3'),
    ]
    return batch.refuse(run,body,tests,['wire'],seeds,3,'feedback')
