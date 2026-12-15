from pathlib import Path
import re

def prepare(src,root):
    def get(name): return (src/(name+'.rs')).read_text()
    mac=get('worker_mac')
    mods=get('worker_modules')
    def section(text,pattern):
        return re.search(pattern+r'.*?\n}',text,re.S)[0].replace('pub(super) ','')+'\n'
    s=section(mac,'pub\\(super\\) enum Recovery')+section(mac,'impl Recovery')
    s+='#[derive(Default)]\n'+section(mac,r'pub\(super\) struct KeyCompletion')+section(mac,'impl KeyCompletion')
    s+=section(get('worker'),'fn admit_signal')
    s+=section(get('worker_haptics'),'impl WorkerCore')
    s+=get('worker_carrier').split('impl WorkerSession {',1)[1].split('    pub(super) fn retry_replies')[0].replace('pub(super) ','')
    s=s.replace('    fn receive_requests(', 'impl WorkerSession {\n    fn receive_requests(')+'}\n'
    s+=section(mods,'impl Publisher')
    s+='#[derive(Default)]\n'+section(mods,r'pub\(super\) struct Projection')+section(mods,'impl Projection')
    tests=get('worker_tests')
    trace=re.findall(r'keys\.(finish|needs_wake)\((\d+)\)',tests)
    assert trace
    trace.extend([('finish',0),('needs_wake',0),('needs_wake',2**64-1),('finish',2**64-1)])
    (root/'keys.rs').write_text('['+','.join(f'({str(op=="finish").lower()},{r})' for op,r in trace)+']')
    return s+Path('oracle/worker.rs').read_text()

def items(s): return [] if s=='-' else list(map(int,s.split(',')))

def array(body,name,t,vals,cap=None):
    body.append(f'var {name}: FixedArray[{t},{max(1,cap or len(vals))}]=fixed_new()')
    for i,v in enumerate(vals): body.append(f'{name}[{i}]={v}')

def view(name,vals):
    return f'{name}.as_slice().take({len(vals)})'

def replay(kind,a,body):
    if kind=='recover':
        n,v,r=a
        body.append(f'return ai_recovery(state: {n}, op: 2, verdict: {v})=={r}')
    elif kind=='signal':
        n,ok,left=a
        body.append(f'return ai_signal(before: {n}, admitted: {ok})=={left}')
    elif kind=='activate':
        g,p,c,result=a
        body.append(f'return ai_activation(gesture: {g}, post: {p}, commit: {c})=={result}')
    elif kind=='haptic':
        closed,old,cues,wake,expected=a
        old,cues,expected=map(items,(old,cues,expected))
        array(body,'queue','u8',old,6)
        array(body,'cues','u8',cues)
        code=2 if wake=='true' else int(len(expected)>len(old))
        body.append(f'let code=ai_haptics(edit queue: queue.as_mut_slice(), count: {len(old)}, cues: {view("cues",cues)}, closed: {closed})')
        body.append(f'if code!={code}: return false')
        body.append(f'if ai_queue_size(closed: {closed}, count: {len(old)}, extra: {len(cues)})!={len(expected)}: return false')
        for i,value in enumerate(expected):
            body.append(f'if ai_emit(batch: {view("queue",expected)}, cursor: {i})!={value}: return false')
        body.append(f'return ai_emit(batch: {view("queue",expected)}, cursor: {len(expected)})==-1')
    elif kind=='module':
        stream,drain,before,n,m,first,settled=a
        for name,t,size in [('state','u32',2),('live','u64',6),('notices','u64',6)]: array(body,name,t,[],size)
        args='edit state: state.as_mut_slice(), edit live: live.as_mut_slice(), edit notices: notices.as_mut_slice()'
        body.extend([f'if ai_modules({args}, id: 1, stamp: 7, payload: 3, start: true, stream: {stream})!=0: return false',
                     f'if ai_modules({args}, id: 2, stamp: 8, payload: 4, start: true, stream: true)!=1: return false'])
        if drain=='true': body.append('if not ai_module_take(edit state: state.as_mut_slice(), count: 2): return false')
        body.extend([f'if ai_settled(state: state.as_slice(), live: live.as_slice())!={before}: return false',
                     f'if ai_modules({args}, id: 1, stamp: 0, payload: 0, start: false, stream: false)!=0: return false',
                     f'if state[0]!={n} or state[1]!={m} or notices[0]!={first} or live[0]!=2: return false',
                     f'return ai_settled(state: state.as_slice(), live: live.as_slice())=={settled}'])
    elif kind=='retire':
        work,replies,cancel,*remaining=map(items,a)
        array(body,'work','u64',work)
        array(body,'replies','u64',replies)
        array(body,'cancel','u64',cancel)
        array(body,'flags','u8',[],len(replies))
        array(body,'keep','u8',[],len(work+replies+cancel))
        body.append(f'if not ai_retire(work: {view("work",work)}, replies: {view("replies",replies)}, separate: {view("flags",replies)}, cancelled: {view("cancel",cancel)}, edit keep: keep.as_mut_slice()): return false')
        at=0
        for group,(original,left) in enumerate(zip((work,replies,cancel),remaining)):
            name='expected'+str(group)
            array(body,name,'u64',left)
            pos='index'+str(len(body))
            body.append(f'var {pos}: u32=0')
            for i,value in enumerate(original):
                body.extend([f'if keep[{at+i}]!=0:',f'\tif {pos}>={len(left)} or {name}[{pos}]!={value}: return false',f'\t{pos}={pos}+1'])
            body.append(f'if {pos}!={len(left)}: return false')
            at+=len(original)
        body.append('return true')
    else: raise ValueError(kind)

def keys(lines):
    body=['var keys: FixedArray[u64,4]=fixed_new()']
    for line in lines:
        _,finish,r,ok,*state=line.split()
        body.append(f'if ai_key(edit keys: keys.as_mut_slice(), finish: {finish}, request: {r})!={ok}: return false')
        for j,v in enumerate(state): body.append(f'if keys[{j}]!={v}: return false')
    return 'pub fn test_ai_keys() -> bool:\n\t'+'\n\t'.join(body)+'\n\treturn true\n'
