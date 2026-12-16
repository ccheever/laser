import json,shutil
from replay import lit

def cases():
    def line(i,v='check',exit=1,at=None,codes=(),target=None):
        return dict(id=f'r-{i:03}',ts='',source='cli',component='exact3',epoch=at if at is not None else i,
                    verb=v,exit=exit,ms=0,errorCodes=codes,target=target)
    def case(lines,notes=(),acks=(),changes=0):
        return [lines,[dict(id=f'n-{i}',ts='',component='exact3',kind=k,summary='sample',receiptRef=r)
                     for i,(k,r) in enumerate(notes)],
                    [dict(ts='',receiptId=s,reason='test') for s in acks],changes]
    yield case([])
    yield case([line(1,exit=0)])
    yield case([line(1)])
    yield case([line(1),line(2,exit=0)])
    retry=[line(1,codes=['Z','Z','B']),line(2,codes=['A','B']),line(3,exit=0)]
    yield case(retry)
    yield case(retry[:-1],[('rough','r-001')],['r-001'])
    yield case(retry,[],['r-001'])
    yield case([line(1,'z',at=30,codes=['UNCODED']),line(2,'a',target=''),line(3,'a'),
                line(4,'a',target='web'),line(5,'z',at=1,codes=['test']),line(6,'a',target='ios')])
    yield case([line(1),line(2),line(3,at=2**64-1,exit=0)])
    yield case([line(1,'a'),line(2,'b'),line(3,'a'),line(4,'b'),line(5,'b',0),line(6,'a',0),
                line(7,'b',codes=['UNCODED','UNCODED']),line(8,'c'),line(9,'b')],[('win','r-002')],['r-001','r-008'])
    yield case([line(1,'é',exit=-1,codes=['π','a','b','a']),line(2,'é',at=0),line(3,'é',0,0)])
    yield case([line(1,at=0),line(2,at=18446744073709551)])
    yield case([line(1,at=0),line(2,at=18446744073709552)])
    yield case([],changes=2)
    yield case([],[('rough','diff-check')],['diff-check'],2)
    yield case([],[],['diff-check'],2)
    for kind in ['win','workaround','need','rough']:
        yield case(retry,[(kind,None)],[],2)
    yield case([line(j,'tool'+str(j%11),0 if j%7==0 else 1,codes=['B','A'+str(j%5)]) for j in range(160)],
               [('workaround','r-011'),('need','r-014'),('win','r-010')],['r-011','r-008'],2)

def compare(run,w,oracle,capture=False):
    import ledger
    original=run.tree/'cli/src/ops/feedback/session.rs'
    shutil.copy(original,w)
    shutil.copy(original.parent/'identity.rs',w)
    ledger.stage(oracle,original,w/'ad_session.rs')
    shutil.copy(oracle/'audit_cases.rs',w)
    (w/'audit-input.jsonl').write_text(''.join(json.dumps(c)+'\n' for c in cases()))
    run.link(w/'audit_cases.rs','audit_cases','-L','.','-lstatic=manual',crates=['serde','contract_syntax','sha2','getrandom'])
    lines=run.run(w/'audit_cases').splitlines()
    assert len(lines)==len(list(cases()))
    out='\n'.join(lines[:-1])+'\n'
    if capture and not (oracle/'audit.jsonl').exists():(oracle/'audit.jsonl').write_text(out)
    assert out==(oracle/'audit.jsonl').read_text()
    return len(lines)

def replay(oracle):
    tests='''
fn xf_expected(g,expected,text: Slice[u8]) -> bool:
    var d: FixedArray[u8,2048]=fixed_new()
    var tmp: FixedArray[u32,256]=fixed_new()
    var result: FixedArray[u32,256]=fixed_new()
    let n=xcli_audit(g:,edit tmp: tmp.as_mut_slice(),edit result: result.as_mut_slice(),edit d: d.as_mut_slice())
    if n!=as_i64(text.len) or not d.as_slice().eq_at(0,text): return false
    for j in 0..<expected.len/4:
        if result[j]!=expected.read_u32_le(j*4): return false
    return true
'''.replace('    ','\t')
    import struct
    keys=['totalReceipts','explainedReceipts','ackedReceipts','unexplainedReceipts','noteCount','workaroundCount','needCount','winCount','uncodedCliFailures']
    for i,(data,(g,(stats,receipts,events,n,fails,uncoded))) in enumerate(zip(cases(),map(json.loads,(oracle/'audit.jsonl').read_text().splitlines()))):
        blob=bytes.fromhex(g)
        rows=[stats[k] for k in keys]+[fails,n,len(events)]
        text=b''
        for j,rec in enumerate(receipts):
            ref=rec['id']
            first=next((k for k,line in enumerate(data[0]) if line['id']==ref),n)
            tag=['unrecovered_failure','retry_streak','diff_check'].index(rec['kind'])
            count=span=code=event=0
            if j<len(events):
                e=events[j]
                count=e['count']
                span=e.get('spanMs',0)
                event=1 if e['eventType']=='retry_streak' else 3
                if 'codeOrTopic' in e:
                    for k in range(first,n):
                        if (data[0][k]['verb'],data[0][k]['target'])!=(e['verb'],e.get('target')):continue
                        codes=data[0][k]['errorCodes']
                        if e['codeOrTopic'] not in codes:continue
                        at=struct.unpack_from('<I',blob,16+32*k+24)[0]
                        code=struct.unpack_from('<I',blob,at+4*codes.index(e['codeOrTopic']))[0]
                        break
                    assert code
            a=len(text)
            text+=rec['description'].encode()
            rows.extend([first,tag,count,span&0xffffffff,span>>32,code,int(rec['explained']),int(rec['acked']),a,len(text),event])
        packet=struct.pack('<'+'I'*len(rows),*rows)
        tests+=f'pub fn test_xcli_audit_{i}() -> bool:\n\treturn xf_expected(g: {lit(blob)},expected: {lit(packet)},text: {lit(text)})\n'
    return tests

def mutations(run,batch,body,tests):
    seeds=[
        ('discard single','if total<2: return 0','if total<1: return 0','audit_3'),
        ('sort codes','if cmp>0: break','if cmp<0: break','audit_4'),
        ('distinct','if cmp==0: return n','if cmp==2: return n','audit_4'),
        ('explanation','if not explained:', 'if explained:', 'audit_6'),
        ('ack','result[r+7]=1','result[r+7]=0','audit_6'),
        ('span','span=span*1000','span=span*999','audit_4'),
        ('clamp','if span>18446744073709551','if span>18446744073709550','audit_11'),
        ('empty','var uncoded=size==0','var uncoded=size==1','audit_2'),
        ('explicit code','s: b"UNCODED"','s: b"other"','audit_7'),
        ('kind','result[r+10]=3','result[r+10]=2','audit_2'),
        ('diff','if changed>0','if changed>2','audit_13'),
        ('workaround','s: b"workaround"','s: b"unknown"','audit_17'),
        ('reference','s: b"diff-check"): explained','s: b"fake"): explained','audit_14'),
        ('open order','a: tmp[j],b: line)<0','a: tmp[j],b: line)>0','audit_7'),
    ]
    return batch.refuse(run,body,tests,['audit'],seeds,4,'feedback')
