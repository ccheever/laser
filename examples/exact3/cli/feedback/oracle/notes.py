import json,shutil,struct
from replay import lit

def cases():
    base=dict(kind='rough',summary='  test  ',capability='client',status='provided',receipt='r-007',reason=' yes ',
              expected='a',observed='b',workaround='fix',detail='d',area='top',code='CODE',seam='file',**{'for':'r-001','cost-min':3})
    for action in ['note','need','checkpoint','ack']:
        defaults={**base,'status':'rough' if action=='checkpoint' else 'provided'}
        for mode in (0,1,2,3):yield action,mode,defaults
        yield action,0,{}
    for k in ['win','rough','workaround','','no','WORKAROUND']:
        yield 'note',0,dict(kind=k,summary='\u2003test\n')
    yield 'note',0,dict(kind='rough')
    yield 'note',0,dict(kind='rough',summary='\r\u3000')
    for n in [-1,0,4294967295,4294967296]:
        yield 'note',0,{'kind':'win','summary':'password=fake','code':'abc','cost-min':n,
                         'expected':'--token a','observed':'pwd=demo','detail':'','workaround':'x'}
    yield 'need',0,dict(capability='')
    for status in ['provided','by-hand','missing','other','']:
        yield 'need',0,dict(capability='project',status=status)
    for status in ['rough','smooth','other','']:
        yield 'checkpoint',0,dict(status=status)
        yield 'checkpoint',0,dict(status=status,area='change',summary='')
    for reason in [None,'','\t','  pwd=demo  ']:
        yield 'ack',0,dict(receipt='id',reason=reason)
    yield 'note',0,dict(kind='win',summary='--token a '*64)
    yield 'note',0,dict(kind='rough',summary='aB1cD2eF3gH4iJ5kL6mN7oP8qR9sT0uV',expected='aB1cD2eF3gH4iJ5kL6mN7oP8qR9sT0uV')

    yield 'checkpoint',0,dict(area='custom',status='rough')

def compare(run,w,oracle,capture=False):
    src=run.tree/'cli/src/ops/feedback'
    s=(src/'mod.rs').read_text()
    (w/'original_notes.rs').write_text(s[s.index('fn act_note('):s.index('fn act_audit(')])
    shutil.copy(oracle/'adapter/notes.rs',w/'adapted_notes.rs')
    s=(src/'session.rs').read_text()
    (w/'note_types.rs').write_text(s[s.rindex('#[derive',0,s.index('pub struct NoteDetail')):s.rindex('#[derive',0,s.index('pub struct BlockingReceipt'))])
    shutil.copy(src/'redact.rs',w)
    shutil.copy(oracle/'note_cases.rs',w)
    (w/'note-input.jsonl').write_text(''.join(json.dumps(c)+'\n' for c in cases()))
    path=w/'adapted_notes.rs'
    path.write_text(path.read_text()+'\n'+(oracle/'adapter/results.rs').read_text())
    run.link(w/'note_cases.rs','note_cases','-L','.','-lstatic=manual',crates=['serde','contract_syntax','sha2','getrandom'])
    out=run.run(w/'note_cases')
    if capture and not (oracle/'notes.jsonl').exists():(oracle/'notes.jsonl').write_text(out)
    assert out==(oracle/'notes.jsonl').read_text()
    return len(out.splitlines())

def packet(args):
    g=bytearray(56)
    for i,key in enumerate(['kind','summary','capability','status','area','receipt','reason','expected','observed','workaround','detail','code','seam','for']):
        if args.get(key) is None:continue
        v=args[key].encode()
        struct.pack_into('<I',g,i*4,len(g))
        g+=struct.pack('<I',len(v))+v
    return bytes(g)

def replay(oracle):
    tests='''
fn xf_note_test(action: u32,cost: i64,g: Slice[u8],code: i64,words,text: Slice[u8]) -> bool:
    var st: FixedArray[u32,16]=fixed_new()
    var raw: FixedArray[u8,1024]=fixed_new()
    var d: FixedArray[u8,2048]=fixed_new()
    var tmp: FixedArray[u8,2048]=fixed_new()
    let n=xcli_note_plan(action:,disabled: code== -1,g:,edit d: raw.as_mut_slice())
    if code<0: return code==n and raw.as_slice().eq_at(0,text)
    if n<=0: return false
    if words.len==0: return true
    let size=xcli_note(action:,g:,summary: raw.as_slice().take(as_u32(n-1)),cost:,edit tmp: tmp.as_mut_slice(),edit d: d.as_mut_slice(),edit state: st.as_mut_slice())
    if size!=as_i64(text.len) or not d.as_slice().eq_at(0,text): return false
    for i in 0..<16:
        if st[i]!=words.read_u32_le(4*i): return false
    return true
'''.replace('    ','\t')
    outputs=list(map(json.loads,(oracle/'notes.jsonl').read_text().splitlines()))
    assert len(outputs)==len(list(cases()))
    for i,((action,mode,args),(result,trace)) in enumerate(zip(cases(),outputs)):
        g=packet(args)
        tag=['note','need','checkpoint','ack'].index(action)+3
        code=-1 if mode==1 else 0
        text=words=b''
        if 'error' in result and len(trace)==1:
            text=result['error'].encode()
            code=-len(text)-2
        elif len(trace)==3:
            item=trace[-1][1]
            text=item.get('summary',item.get('reason','')).encode()
            lengths=[len(text)]
            for key in ['expected','observed','workaround','detail']:
                value=item.get('detail',{}).get(key)
                lengths.append(0xffffffff if value is None else len(value.encode()))
                if value is not None:text+=value.encode()
            refs=[]
            for key,idx in [('area',4),('capability',2),('status',3),('errorCode',11),('seam',12),('receiptRef',13)]:
                offset=struct.unpack_from('<I',g,idx*4)[0]
                if key not in item:refs.append(0)
                elif offset:refs.append(offset)
                else:
                    assert item[key]=='milestone'
                    refs.append(0xffffffff)
            words=struct.pack('<16I',item['secretMatches'],item['highEntropyHits'],*lengths,*refs,
                              item.get('costMin',0),int('costMin' in item),int('detail' in item))
        cost=args.get('cost-min',-1)
        tests+=f'pub fn test_xcli_author_{i}() -> bool:\n\treturn xf_note_test(action: {tag},cost: {cost},g: {lit(g)},code: {code},words: {lit(words)},text: {lit(text)})\n'
    return tests

def mutations(run,batch,body,tests):
    seeds=[
        ('disabled','if disabled: return -1','if not disabled: return -1','author_1'),
        ('kind','if kind==0','if kind!=0','author_4'),
        ('kind value','s: b"workaround")','s: b"unknown")','author_22'),
        ('summary','xf_copy_trim(g:,at: summary','xf_copy_trim(g:,at: kind','author_0'),
        ('capability','action==4 and cap==0','action==4 and cap!=0','author_9'),
        ('status','s: b"by-hand"','s: b"byhand"','author_34'),
        ('default area','state[7]=0xffffffff','state[7]=0','author_38'),
        ('reason','at: g.read_u32_le(24)','at: g.read_u32_le(20)','author_15'),
        ('details','state[3+i]=as_u32(size)','state[3+i]=0','author_0'),
        ('secrets','state[0]+=stats[0]','state[0]+=0','author_28'),
        ('entropy','state[1]+=stats[1]','state[1]+=0','author_51'),
        ('cost','cost<=4294967295','cost<4294967295','author_30'),
    ]
    return batch.refuse(run,body,tests,['notes'],seeds,4,'feedback')
