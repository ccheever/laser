"""Expected lock, lease, engine and refusal order for the K host protocol."""
from pathlib import Path

def cases(test):
    tests=[]
    def trace(name,job,arg,events,answer=0,error=0):
        body=['var f: FixedArray[u64,15]=fixed_new()',
              f'var op=ce_windows_begin(edit f: f.as_mut_slice(), owner: 39, job: {job}, arg: {arg})']
        for i,event in enumerate(events):
            if isinstance(event,int): event=(event,)
            code,value,other,status,index,payload=(*event,*([0]*(4-len(event))),None,None)[:6]
            body.append(f'if op!={code} or f[0]!={i+1} or f[1]!=39 or f[2]!={code}: return false')
            if index is not None: body.append(f'if f[3]!={index}: return false')
            if payload is not None: body.append(f'if f[4]!={payload}: return false')
            body.append(f'let h{i}=f[3]')
            body.append(f'op=ce_windows_complete(edit f: f.as_mut_slice(), serial: {i+1}, owner: 39, op:, handle: h{i}, status: {status}, value: {value}, other: {other})')
        body.append(f'if op!=0 or f[8]!={answer} or f[9]!=0 or f[10]!=0 or f[12]!={error}: return false')
        tests.append(test('effect_'+name,body))
    trace('register',1,0,[10,(1,1<<32),20,(1,3),(21,1,0,0,3),22,11])
    trace('fresh',1,0,[10,(1,1),(21,0,0,0,1),11])
    trace('update',2,0,[10,(2,1<<32),20,2,11])
    trace('retry_limit',2,0,[10,(2,1<<32),20,(2,1<<32),11],error=1)
    trace('missing',3,0,[10,3,11])
    trace('remove',3,0,[10,(3,2),(21,1,0,0,2),22,11])
    trace('find',4,0,[10,(4,1),11],1)
    trace('count',5,0,[10,(5,9),11],9)
    trace('snapshot',8,0,[12,8,13])
    trace('fence',7,0,[12,(7,2**64-1),14,13,10,(15,2,2),(16,2,0,0,0,2),11,
                      (17,0,0,0,0),18,23,(17,1,0,0,1),23,19],2**64-1)
    trace('scheme',6,0,[6,10,(15,1,2),(16,1),11,17,18,23,19])
    trace('empty',6,0,[6,10,15,11])
    trace('open',9,0,[17,18])
    trace('closed',9,0,[(17,1)])
    trace('short',6,0,[6,10,(15,2,1),11],error=2)
    trace('overflow',6,0,[6,10,(15,4294967295,4294967295),11],error=2)
    trace('paged_count',6,1,[6,10,(15,4294967295,4294967295),(16,0),11],error=2)
    trace('partial',6,0,[6,10,(15,2,2),(16,1),11,19],error=2)
    trace('poison',7,0,[(12,0,0,2)],error=2)
    trace('cancel',7,0,[12,(7,0,0,4),(13,0,0,2)],error=4)
    trace('cancel_delivery',6,0,[6,10,(15,2,2),(16,2),11,17,(18,0,0,4),19],error=4)
    trace('attach',30,15,[31,32,(33,0,0,0,0,1),34,35])
    trace('secondary',30,4,[(33,0,0,0,0,0),34,35])
    trace('no_sync',40,0,[])
    trace('same_epoch',40,1,[40])
    trace('sync',40,1,[(40,63),41,42,43,44,45,46],1)
    trace('sync_short',40,1,[(40,64)],error=1)
    trace('unrouted',50,6,[],10)
    trace('bad_wire',50,1,[(51,7),(52,0,0,3)],error=3)
    prefix=[(51,7),(52,1),(53,99,99),(54,17,17)]
    trace('invalid',50,1,prefix+[55],18)
    trace('redirect',50,1,prefix+[(55,1),(56,2)],16)
    trace('apply',50,1,prefix+[(55,1),56,(57,1,0,0,0,0)])
    trace('held',50,1,prefix+[(55,1),(56,1),(57,0,0,0,0,1)],17)
    trace('modal_idle',60,0,[])
    trace('modal_refused',60,1,[],3)
    trace('modal_no_session',60,2,[61])
    trace('modal_changed',60,3,[(61,1),(62,1),63],1)
    trace('modal_commit_refused',60,3,[(61,1),(62,2)],2)
    trace('pop',71,0,[(51,5),(72,0,0,0,0,1)])
    trace('take_large',70,0,[(51,4294967296),(72,0,0,0,0,4294967296)])
    trace('pop_large',71,0,[(51,4294967296),(72,0,0,0,0,1)])
    trace('take',70,0,[(51,5),(72,0,0,0,0,5)])
    for i,line in enumerate(Path('oracle/vectors.tsv').read_text().splitlines()):
        tag,*data=line.split('\t')
        if tag=='restore':
            schema,digest,epoch,actual,answer=data
            events=[(51,7),(52,int(schema)),(53,int(digest),int(actual)),(54,int(epoch),1)]
            code={'unsupported nav snapshot schema 0':11,'nav snapshot route table digest mismatch':12,
                  'nav snapshot auth_epoch mismatch':13,'accepted':0}[answer]
            trace('restore_'+str(i),50,1,events[:code-9] if code else events+[(55,1),56,(57,1)],code)
        if tag=='sync':
            _,_,applied,n=data
            trace('sync_'+str(i),40,int(applied=='true'),[(40,29+32*int(n)),41,43,44,45]+[46]*int(n) if applied=='true' else [],int(applied=='true'))
    body=['var f: FixedArray[u64,15]=fixed_new()',
          'if ce_windows_begin(edit f: f.as_mut_slice().take_mut(14), owner: 9, job: 4, arg: 0)!=255: return false',
          'if ce_windows_begin(edit f: f.as_mut_slice(), owner: 0, job: 4, arg: 0)!=255: return false',
          'if ce_windows_begin(edit f: f.as_mut_slice(), owner: 9, job: 0, arg: 0)!=255: return false',
          'if ce_windows_begin(edit f: f.as_mut_slice(), owner: 9, job: 4, arg: 0)!=10: return false']
    for size,serial,owner,op,handle,result in [(14,1,9,10,0,255),(15,2,9,10,0,255),(15,1,8,10,0,255),
             (15,1,9,11,0,255),(15,1,9,10,1,255),(15,1,9,10,0,4),(15,1,9,10,0,255),
             (15,2,9,4,0,11),(15,3,9,11,0,0),(15,3,9,0,0,255)]:
        body.append(f'if ce_windows_complete(edit f: f.as_mut_slice().take_mut({size}), serial: {serial}, owner: {owner}, op: {op}, handle: {handle}, status: 0, value: 0, other: 0)!={result}: return false')
    return ''.join(tests)+test('effect_stale',body)
