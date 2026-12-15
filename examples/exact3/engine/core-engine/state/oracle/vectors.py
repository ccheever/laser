import json
from pathlib import Path

def lit(s):
    return 'b"'+''.join(f'\\x{x:02x}' for x in bytes.fromhex(s))+'"'

def test(name,lines):
    return f'@export_abi\npub fn test_ce_state_{name}() -> bool:\n' + ''.join('\t'+x+'\n' for x in lines)+ '\treturn true\n\n'

def journal(data):
    tests=Path('oracle/journal_tests.lsrk').read_text()
    count=0
    for line in data.rstrip('\n').split('\n'):
        tag,*args=line.split('\t')
        if tag=='roots':
            owners,indices=args
            ids=json.loads(indices)
            lines=[f'var slots: FixedArray[u32, {len(ids)}]=fixed_new()',
                   f'if ce_initial_writes(owned: {lit(owners)}, edit slots: slots.as_mut_slice())!={len(ids)}: return false']
            lines+=[f'if slots[{i}]!={slot}: return false' for i,slot in enumerate(ids)]
        elif tag=='write':
            name,v,output=args
            n=len(output)//2
            lines=[f'var dst: FixedArray[u8, {n}]=fixed_new()',
                   f'if ce_write(name: {lit(name)}, value: {lit(v)}, edit text: dst.as_mut_slice())!={n}: return false',
                   f'if not dst.as_slice().eq_at(0,{lit(output)}): return false']
        elif tag=='turn':
            i,arrival,index,cause,verdict,url,result=args
            a,b=json.loads(arrival)
            x,y=json.loads(result)
            lines=['var rows: FixedArray[u64, 11]=fixed_new()', 'var saved: FixedArray[u8, 3]=fixed_new()',
                   f'if ce_record(edit rows: rows.as_mut_slice(), n: 0, index: {int(i)+7}, cause: 123, writes: 0, verdict: {i}, released: 1, cancelled: 2, url: b"/\\xc3\\xa9", edit saved: saved.as_mut_slice(), ingress: {a}, observed: {b})!=0: return false',
                   f'if not saved.as_slice().eq_at(0,{lit(url)}): return false']
            lines+=[f'if rows[{k}]!={v}: return false' for k,v in enumerate([index,cause,0,0,verdict,1,2,3,x,y,0])]
        else: continue
        tests+=test('journal_'+str(count),lines)
        count+=1
    # The first writes are the entire initial batch in root order.
    source=expected=''
    ends=[]
    rows=[]
    for line in [line for line in data.rstrip('\n').split('\n') if line.startswith('write\t')][:len(ids)]:
        _,name,value,output=line.split('\t')
        source+=name
        ends.append(len(source)//2)
        source+=value
        ends.append(len(source)//2)
        rows.extend([len(expected)//2,(len(expected)+len(name))//2])
        expected+=output
        rows.extend([len(expected)//2,0])
    lines=[f'var ends: FixedArray[u32, {len(ends)}]=fixed_new()',
        f'var rows: FixedArray[u32, {len(rows)}]=fixed_new()',
        f'var dst: FixedArray[u8, {len(expected)//2}]=fixed_new()']
    lines+=[f'ends[{i}]={v}' for i,v in enumerate(ends)]
    lines+=[f'if ce_state_write_batch(input: {lit(source)}, ends: ends.as_slice(), edit text: dst.as_mut_slice(), edit rows: rows.as_mut_slice())!={len(ids)}: return false',
            f'if not dst.as_slice().eq_at(0,{lit(expected)}): return false']
    lines+=[f'if rows[{i}]!={v}: return false' for i,v in enumerate(rows)]
    tests+=test('initial_batch',lines)
    return tests,count

faults={'journal':[('rows[p+1]=used+name.len','rows[p+1]=used'),('if owned[i]==0: count+=1', 'if owned[i]!=0: count+=1'),('edit w:, s: name)', 'edit w:, s: b"")'),('rows[p+6]=cancelled','rows[p+6]=released')]}

def utf(text):
    return lit(text.encode().hex())

def boolean(x):
    return 'true' if x else 'false'

def refusal(data):
    tests=Path('oracle/refusal_tests.lsrk').read_text()
    count=0
    for line in data.rstrip('\n').split('\n'):
        case,a,b,*_=(line+'\t').split('\t')
        lines=['var dst: FixedArray[u8, 256]=fixed_new()']
        if case=='fault':
            kind,core,layout,field,names,trap,x,y,name,named=json.loads(a)
            tag,verdict,retry,key,windows,msg=json.loads(b)
            lines.append(f'if ce_delivery(kind: {kind}, core: {core}, layout: {boolean(layout is not None)})!={(tag<<32)+verdict}: return false')
            leaf=(trap+[0])[0]
            outer=trap[4] if len(trap)>4 else 0
            text=layout or field
            for bit,s in [(0,key),(65536,windows)]:
                lines+=[f'if ce_reason_key(tag: {tag}, kind: {kind}, leaf: {leaf}, outer: {outer}, retry: {boolean(retry)}, layout: {boolean(layout)}, selection: {bit}, text: {utf(text)}, edit dst: dst.as_mut_slice())!={len(s.encode())}: return false',
                        f'if not dst.as_slice().eq_at(0,{utf(s)}): return false']
            if tag==2:
                lines+=[f'var trap: FixedArray[u32, {max(1,len(trap))}]=fixed_new()']
                lines+=[f'trap[{i}]={v}' for i,v in enumerate(trap)]
                lines+=[f'if ce_action_refusal_message(kind: {kind}, retry: {boolean(retry)}, named: {boolean(named)}, detailed: false, action: {utf(name)}, field: {utf(field)}, names: {utf(names)}, trap: trap.as_slice(), x: {x}, y: {y}, edit dst: dst.as_mut_slice())!={len(msg.encode())}: return false',
                        f'if not dst.as_slice().eq_at(0,{utf(msg)}): return false']
        elif case=='reader':
            lines+=[f'if ce_reason_key(tag: 2, kind: 2, leaf: 20, outer: {a}, retry: false, layout: false, selection: 0, text: b"", edit dst: dst.as_mut_slice())!={len(b)}: return false',
                    f'if not dst.as_slice().eq_at(0,{utf(b)}): return false']
        else: continue
        tests+=test('fault_'+str(count),lines)
        count+=1
    return tests,count

faults['refusal']=[('if y>=92:', 'if y>=91:'),('if key>=14:', 'if key>=13:'),('if at<=c:', 'if at<c:'),('core==0 or core==1','core==1'),('action.retry','action.again'),('if detailed:', 'if not detailed:'),('router=0','router=1')]

def state(data):
    tests=Path('oracle/state_tests.lsrk').read_text()
    count=0
    for line in data.rstrip('\n').split('\n'):
        tag,*args=line.split('\t')
        if tag=='metric':
            sample,scale,result,platform=args
            call=f'ce_state_scaled_metric(bits: {sample}, scale: {scale})'
            if int(result)==0x7fc00000:
                lines=[f'let actual=f32_from_bits({call})','if actual==actual: return false']
            else:
                lines=[f'if {call}!={result}: return false']
        elif tag=='sibling':
            box,rooted,origin,epoch,primary,scheme,pending,pts,pref,font,images,dark,button,env,prefs,vp,inset=json.loads(args[0])
            lines=['var w: FixedArray[u64, 17]=fixed_new()', 'var h: FixedArray[u64, 10]=fixed_new()',
                   'var r: FixedArray[u64, 12]=fixed_new()',f'w[1]={box}','w[2]=1','w[4]=1',
                   'w[8]=0xffffffffffffffff','w[10]=2','w[11]=1','w[14]=1','w[15]=1',
                   'h[6]=1','h[7]=1','h[8]=1',
                   'if ce_state_window_copy(sibling: true, edit row: w.as_mut_slice())!=0: return false',
                   'if ce_state_host_copy(sibling: true, edit row: h.as_mut_slice())!=0: return false',
                   f'if w[2]!={rooted} or w[4]!={origin} or w[8]!={epoch} or w[9]!={primary} or w[10]!={scheme} or w[11]!={pending} or w[14]!={pts}: return false',
                   f'if h[6]!={images} or h[7]!={dark}: return false',
                   f'if ce_state_setting(boxed: w[1]!=0, preferences: 19, font: 0x41ac0000, body: 0x41800000, setting: 0)!={pref}: return false',
                   f'if ce_state_setting(boxed: w[1]!=0, preferences: 19, font: 0x41ac0000, body: 0x41800000, setting: 1)!={font}: return false',
                   'if ce_state_session(host: h.as_slice(), window: w.as_slice(), preferences: 19, session: 81, edit dst: r.as_mut_slice())!=0: return false',
                   f'if r[8]!={button} or r[6]!={env} or r[7]!={prefs} or r[4]!={vp} or r[5]*3!={inset}: return false']
        elif tag=='forget':
            old,n,before,kept,nxt,result=map(int,args)
            lines=[f'if ce_forget(forgotten: {old}, before: {before}, count: {n})!={result}: return false',
                   f'if ce_next_index(forgotten: {old}, count: {n})!={nxt}: return false',
                   f'if ce_since(forgotten: {old}, start: {before}, count: {n})!={n-kept}: return false']
        elif tag=='env':
            width,vp,area,font=args
            lines=[f'if ce_state_points({width})!={vp} or ce_state_points({width})!={area}: return false',
                'let w=ce_window_new(viewport: 1, body: 2, points: 0)',
                'let e=CeBoxedEnv(announced_keyboard: 0, preferences: 42, env: 3, font: 4)',
                f'if ce_font_points(w:, env: e, body: 0x41800000)!={font}: return false']
        else: continue
        tests+=test('state_'+str(count),lines)
        count+=1
    return tests,count
faults['state']=[('header[2]=as_u64(kept)','header[2]=as_u64(m)'),('count: count-1','count: count'),('64.0','63.0'),('and not recovering','and recovering'),('if indices[mid]<turn','if indices[mid]<=turn')]

def clock_arm(data):
    tests=Path('oracle/clock_arm_tests.lsrk').read_text()
    count=0
    lines=['var q: FixedArray[u64, 211]=fixed_new()','var arm=ce_clock_arm_new()',
           'let item=CeQueuedInput(arrival_ms: 0, event: 1, present: 0, secure: 0, captured: 0, wake: 0, arrival: 0, order: 0, worker_ms: 0)']
    for line in data.rstrip('\n').split('\n'):
        tag,*args=line.split('\t')
        if tag=='queue_floor':
            n,at,floor,v,after=args
            seq=['var q: FixedArray[u64, 211]=fixed_new()',f'for i in 0..<{n}:',
                 '\tlet ingress=~f64_to_bits(i64_to_f64(as_i64(i+1)))',
                 '\tif ce_state_enqueue(edit q: q.as_mut_slice(), legacy: 0, present: false, secure: false, captured: false, ingress:, observed: 0, order: 0, worker: 0)!=EA_QUEUED: return false',
                 'let floor=ce_state_floor(now: 0.0, last: 0, q: q.as_slice())',
                 f'if f64_to_bits(floor)!={floor}: return false',
                 f'let v=ce_post_at(mode: 0, at_ms: f64_from_bits({at}), floor:, refused: 0, count: ce_posted_len(q.as_slice()))',
                 f'if v!={v}: return false',
                 'if v==EA_QUEUED:',
                 f'\tif ce_state_enqueue(edit q: q.as_mut_slice(), legacy: 0, present: false, secure: false, captured: false, ingress: {int(at)^0xffffffffffffffff}, observed: 0, order: 0, worker: 0)!=v: return false',
                 f'if ce_posted_len(q.as_slice())!={after}: return false']
            tests+=test('queue_floor_'+str(count),seq)
            count+=1
            continue
        if tag=='commit':
            old,new,last,now,floor=args
            seq=['var q: FixedArray[u64, 211]=fixed_new()',
                 f'let last=ce_state_max_arrival(old: {int(old)^0xffffffffffffffff}, ingress: {int(new)^0xffffffffffffffff})',
                 f'if ~last!={last}: return false',
                 f'if f64_to_bits(ce_state_floor(now: f64_from_bits({now}), last:, q: q.as_slice()))!={floor}: return false']
            tests+=test('commit_'+str(count),seq)
            count+=1
            continue
        if tag=='mode':
            clock,shown,mode,refused=args
            lines.append(f'if ce_state_mode(clock: {clock}, shown: {shown})!={mode} or ce_refuses_raw_clock(mode: {mode}, selected: false, live: false, clock: true)!={refused}: return false')
            count+=1
            continue
        if tag=='worker':
            live,floor,stamp,v,a,o,w=args
            seq=['var plan: FixedArray[u64, 5]=fixed_new()',
                f'if ce_post_worker_input(count: 1, refused: 0, live: {live}, floor: f64_from_bits({floor}), stamp: {stamp}, edit plan: plan.as_mut_slice())!={v}: return false',
                f'if plan[0]!={a} or plan[1]!={o} or plan[2]!={w}: return false']
            tests+=test('worker_'+str(count),seq)
            count+=1
            continue
        if tag=='settle':
            order,worker,ingress,obs,commit,now,v,by,sampled,observation,settled,end=json.loads(args[0])
            seq=['var plan: FixedArray[u64, 5]=fixed_new()',
                f'if ce_settle_timed_arrival(ingress: {ingress}, observed: {obs}, order: {order}, worker: f64_from_bits({worker}), live: true, opened: true, sample: 20.0, now: f64_from_bits({now}), edit plan: plan.as_mut_slice())!={v}: return false',
                f'if plan[0]!={by} or plan[1]!={ingress} or plan[2]!={observation} or plan[4]!={sampled}: return false',
                f'if f64_to_bits(ce_finish_timed_arrival(committed: {boolean(commit)}, opened: true, sample: plan[4], now: f64_from_bits({settled})))!={end}: return false']
            tests+=test('settled_'+str(count),seq)
            count+=1
            continue
        if tag!='post': continue
        i,n,bits,v,after=args
        lines+=[f'if ce_posted_len(q.as_slice())!={n}: return false',
                f'let f{i}=ce_clock_floor(now: 0.0, arm:, q: q.as_slice())',
                f'if ce_post_at(mode: 0, at_ms: f64_from_bits({bits}), floor: f{i}, refused: 0, count: {n})!={v}: return false',
                f'if ce_push_input(edit q: q.as_mut_slice(), item:, ingress: {int(bits)^0xffffffffffffffff}, observed: 0, owner: 0)!={v}: return false',
                f'if ce_posted_len(q.as_slice())!={after}: return false']
        count+=1
    tests+=test('posts',lines)
    return tests,count

faults['clock_arm']=[('return serial+1','return serial+2'),('key=src[p]-%base','key=src[p]+%base'),('deadline<=f64_from_bits','deadline<f64_from_bits'),('if live or halted:','if live and halted:')]
faults['clock_arm'] += [('row[1]=row[0]', 'row[1]=row[0]+1'), ('slots[2]=released', 'slots[2]=0')]
faults['state'] += [('w.in_flight=0','w.in_flight=1'), ('if tag>11:', 'if tag>=11:'), ('if op==1: answer=handle', 'if op==1: answer=0'), ('if modal or not parent:', 'if modal and not parent:')]

faults['clock_arm'].append(('if n>CE_STATE_QUEUE: return floor','if n>=CE_STATE_QUEUE: return floor'))
faults['refusal'].append(('or c==13 or c==34', 'or c==34'))
faults['journal'].append(('s: value, p:, js: false', 's: value, p:, js: true'))
