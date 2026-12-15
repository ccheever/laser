def literal(s):
    return 'b"'+''.join(chr(v) if 32<=v<=126 and v not in (34,92) else f'\\x{v:02x}'
                         for v in (s.encode() if isinstance(s,str) else s))+'"'

def flag(b):
    return str(bool(b)).lower()

def group(name,body,init=()):
    assert body,name
    fields=[f'pub fn test_sw_{name}() -> bool:','\tfacets no_gc, fuel']
    fields.extend('\t'+line for line in init)
    fields.extend('\tif '+line+': return false' for line in body)
    return '\n'.join(fields+['\treturn true',''])

def build_cases(rows):
    checks=[]
    spans=[]
    for row in rows:
        if row[0]=='range':
            _,a,b,answer=row
            spans.append(f'sw_changed(before: {literal(a)}, after: {literal(b)}, edit span: span.as_mut_slice())!={int(bool(answer))}')
            if answer:
                spans.extend(f'span[{i}]!={v}' for i,v in enumerate(answer['range']))
        if row[0]!='build':continue
        _,op,old,key,item,reopened,res=row
        checks.append(f'sw_build(op: {op}, old: {literal(old)}, fresh: {literal(key)}, input: {int(bool(item))}, reopened: {flag(reopened)}, edit keys: keys.as_mut_slice(), edit steps: steps.as_mut_slice())!=1')
        prev=res['previous_key']
        checks.append(f'not keys.as_slice().eq_at(0,{literal(res["key"]+(prev or ""))})')
        words=[len(res['key']), int(prev is not None), len(res['steps'])]
        for step in res['steps']:
            name=step['name']
            tag=['','publication','page'].index(name)
            checks.append(f'sw_name(tag: steps[{len(words)}], edit dst: dst.as_mut_slice())!={len(name)}')
            checks.append(f'not dst.as_slice().eq_at(0,{literal(name)})')
            assert not step['inputs'] or step['inputs']==[item]
            words += [tag,int(step['status']=='reused'),len(step['inputs']),int(step.get('elapsed_ms') is not None)]
        checks.extend(f'steps[{i}]!={v}' for i,v in enumerate(words))
    return group('ranges',spans,['var span: FixedArray[u32,4]=fixed_new()'])+group(
        'steps',checks,['var keys: FixedArray[u8,128]=fixed_new()','var steps: FixedArray[u32,11]=fixed_new()','var dst: FixedArray[u8,16]=fixed_new()'])

def lookup_cases(rows):
    checks=[]
    for row in rows:
        if row[0]!='lookup': continue
        _,doc,exists,result=row
        error=result.get('Err','')
        status=0
        if doc is None: status=3
        elif error.startswith('Read toolchain manifest'): status=2
        elif 'no browser part pin' in error: status=1
        if doc is not None:
            checks.append(f'sw_manifest(s: {literal(doc)}, edit pin: pin.as_mut_slice())!={status}')
        if status==0:
            checks.append(f'not pin.as_slice().eq_at(0,{literal("a"*64)})')
        op=[3,8,7,2][status]
        checks.append(f'sw_lookup(last: 1, status: {status}, parent: true)!={op}')
        if op in (2,3):
            checks.append(f'sw_lookup(last: {op}, status: {int(not exists and op==3)}, parent: true)!={4 if "Ok" in result else 10}')
        if error:
            code=10 if op in (2,3) else op
            detail=''
            if code==7:
                prefix,suffix='Read toolchain manifest: ','; refetch the pin'
                assert error.startswith(prefix) and error.endswith(suffix)
                detail=error[len(prefix):-len(suffix)]
            checks.append(f'sw_lookup_reason(op: {code},detail: {literal(detail)},edit dst: msg.as_mut_slice())!={len(error.encode())}')
            checks.append(f'not msg.as_slice().eq_at(0,{literal(error)})')
    return group('lookup',checks,['var pin: FixedArray[u8,64]=fixed_new()','var msg: FixedArray[u8,192]=fixed_new()'])

def carrier_cases(rows):
    checks=[]
    for row in rows:
        if row[0]=='capture':
            _,secure,accepted,failed,record,answer,disposition=row
            d=['Keep','SecureType','Omit'].index(disposition)
            bad='Err' in answer['result']
            cap=f'sw_capture(secure: {secure}, accepted: {accepted})'
            if bad and 'invalid type capture' in answer['result']['Err']['message']:
                checks.append(cap+'!=3')
                cap='0'
            checks.append(f'sw_journal(typing: true, failed: {flag(bad)}, disposition: {cap})!={d}')
        if row[0]=='wire' and 'set_token' in row[1]:
            i=row[1]['set_token']['offer']
            checks.append(f'sw_next({i-1})!={i}')
        if row[0]=='record' and isinstance(row[1],dict) and 'press' in row[1]:
            miss=row[1]['press']=='missing'
            stale=row[1]['press']=='stale'
            code=['','session.no-selection','session.no-target','session.refused'].index(row[2]['result']['Err']['id'])
            checks.append(f'sw_reply(stale: {flag(stale)}, refused: {flag(not stale)}, missing: {flag(miss)}, error: false, typing: false, capture: false)!={code}')
    return group('journal',checks)

def undo_cases(rows):
    checks=[]
    for row in rows:
        if row[0]!='splice':continue
        _,before,was,written,p,sha,res=row
        expected=res.get('Ok')
        n=len(expected.encode()) if expected is not None else -2
        checks.append(f'sw_splice(before: {literal(before)}, was: {literal(was)}, written: {literal(written)}, sha: {literal(sha)}, start: {p}, edit dst: dst.as_mut_slice(), edit range: span.as_mut_slice()) != {n}')
        if expected is not None:
            checks.append(f'not dst.as_slice().eq_at(0,{literal(expected)}) or span[0]!={p} or span[1]!={p+len(was.encode())}')
        else:
            checks.append(f'sw_undo_reason(code: 9, file: b"app.contract", edit dst: dst.as_mut_slice())!={len(res["Err"])}')
            checks.append(f'not dst.as_slice().eq_at(0,{literal(res["Err"])})')
    return group('splices',checks,['var dst: FixedArray[u8,128]=fixed_new()','var span: FixedArray[u32,2]=fixed_new()'])

def transition_cases():
    checks=[]
    def cases(name,labels,rows):
        for *args,expected in rows:
            text=', '.join(k+': '+(str(v) if type(v)==int else flag(v)) for k,v in zip(labels.split(),args))
            checks.append(f'sw_{name}({text})!={expected}')
    t,f=True,False
    cases('inverse','last replay token ok',[
        (0,f,f,t,1),(0,t,t,t,2),(0,t,f,f,3),(1,f,f,f,9),(1,f,t,t,2),(1,f,f,t,3),
        (3,f,f,f,10),(3,f,f,t,4),(4,f,f,f,9),(4,f,f,t,5),(5,f,f,t,6),
        (6,f,f,f,8),(6,f,f,t,7),(7,f,f,t,11)])
    cases('design','last replay plain ok',[
        (0,f,f,t,1),(1,t,f,t,2),(1,f,f,f,14),(2,f,f,f,15),(2,t,t,t,3),(2,f,t,t,4),
        (3,t,t,f,15),(3,t,t,t,4),(4,f,f,f,13),(4,t,t,t,5),(5,t,t,f,13),(5,f,t,t,6),
        (6,f,t,t,7),(6,f,f,t,12),(6,t,f,t,16),(11,t,t,t,17),(12,f,f,t,17),
        *[(op,t,t,t,op+1) for op in range(7,11)],
        *[(op,r,t,f,16 if r else 12) for op in range(7,11) for r in [f,t]]])
    cases('replacement','last ok',[(0,t,1),(1,t,2),(2,t,3),(2,f,5),(3,t,4),(4,t,5)])
    cases('close','drop_host closed expected last ok',[
        (t,t,f,0,t,0),(t,f,t,0,t,1),(f,f,f,0,t,6),(f,f,t,0,t,3),(t,f,t,1,f,2),(t,f,f,1,t,3),
        (t,f,f,2,f,3),(f,t,t,3,f,7),(t,t,t,3,f,4),(f,t,t,3,t,4),(t,t,t,4,f,0),(f,t,t,4,f,8),(f,t,t,4,t,5),(f,t,t,5,t,0)])
    checks+=['sw_hold(true)','not sw_hold(false)']
    cases('transport','tag last ok',[
        (0,0,t,3),(1,0,t,1),(2,0,t,2),(3,0,t,3),(4,0,t,8),
        (1,1,t,3),(1,1,f,6),(2,2,t,3),(2,2,f,6),(1,2,t,8),(2,1,t,8),
        (0,3,t,4),(0,3,f,7),(0,4,t,5),(0,4,f,7),(1,5,t,8)])
    cases('locate','placed last result timed',[
        (f,0,0,f,2),(t,0,0,f,1),(f,6,0,t,7),(t,7,0,t,9),(t,7,1,f,8),(t,8,0,t,10),
        *[(op==1,op,result,timed,action) for op in [1,2] for result,timed,action in
            [(0,t,6),(0,f,7),(1,t,3),(2,f,4),(3,f,5)]]])
    checks += [f'sw_offering(tag: {tag},checked: {flag(checked)})!={flag(0<tag<4 and checked)}'
               for tag in range(5) for checked in [f,t]]
    return group('transitions',checks)

def session_cases(rows):
    checks=[]
    def call(event,ident=0,a=0,b=0,want=1):
        checks.append(f'sw_session(edit state: s.as_mut_slice(), event: {event}, id: {ident}, applied: {a}, presented: {b})!={want}')
    checks.append('sw_session(edit state: s.as_mut_slice().take_mut(11),event: 0,id: 0,applied: 0,presented: 0)!=0')
    call(0)
    call(5,0,1,1)
    call(6)
    call(6,want=2)
    for row in rows:
        if row[0]=='checkpoint':
            call(8)
            call(8,want=0)
            checks.append('s[7]!=1 or s[4]!=0 or s[5]!=0 or s[6]!=0')
            call(9 if 'Ok' in row[2] else 10)
            checks.append(f's[4]!={row[4]["applied"]} or s[5]!={row[4]["presented"]} or s[7]!=0')
            checks.append('s[8]!=0 or s[9]!=0 or s[10]!=0')
    call(10,want=0)
    call(2,want=0)
    call(3,want=0)
    call(1)
    call(2,2,want=0)
    call(2,1,8,5)
    call(2,1,want=0)
    call(5,want=0)
    call(4,2,want=0)
    call(4,1)
    checks.append('s[4]!=0 or s[5]!=0 or s[1]!=0 or s[2]!=0 or s[3]!=0')
    call(1,want=2)
    call(2,2,8,5,2)
    call(3,2,want=2)
    checks.append('s[4]!=8 or s[5]!=5 or s[1]!=0 or s[2]!=0 or s[3]!=0')
    call(6)
    call(7)
    call(6)
    call(12,want=0)
    call(11)
    call(1,want=0)
    call(0)
    checks.append('s[0]!=0 or s[4]!=0 or s[5]!=0 or s[6]!=0 or s[11]!=0')
    checks.append('sw_holder()!=1')
    for i,name in enumerate(['web','web','clock']):
        checks.append(f'sw_about(field: {i},edit dst: dst.as_mut_slice())!={len(name)} or not dst.as_slice().eq_at(0,{literal(name)})')
    checks.append('sw_about(field: 3,edit dst: dst.as_mut_slice()) != -2')
    for last in range(14):
        good=[1,2,3,5,5,6,7,8,9,10,11,12,0,14][last]
        bad=[1,14,14,14,14,14,14,13,14,14,13,14,14,14][last]
        for ok,expected in [(True,good),(False,bad)]:
            checks.append(f'sw_start(last: {last},ok: {flag(ok)},reclaimed: false,exists: true)!={expected}')
        if last==3:
            checks.append('sw_start(last: 3,ok: true,reclaimed: true,exists: true)!=4')
            checks.append('sw_start(last: 3,ok: true,reclaimed: true,exists: false)!=5')
        for ok,expected in [(True,[1,2,3,4,5,6,7,8,9,10,0,12,13,13][last]),
                            (False,[1,13,13,13,13,12,12,11,11,11,0,12,13,13][last])]:
            checks.append(f'sw_replay(last: {last},ok: {flag(ok)})!={expected}')
    for tag in [1,2,3]:
        checks.append(f'sw_decide(prepared: {tag},accept: true)!={tag}')
        checks.append(f'sw_decide(prepared: {tag},accept: false)!=0')
    for a in [False,True]:
        for b in [False,True]:
            checks.append(f'sw_style(imports: {flag(a)},equal: {flag(b)})!={1 if not a else (0 if b else 2)}')
            checks.append(f'sw_publish_position(offered: {flag(a)},selection: {flag(b)})!={flag(not a and not b)}')
            for c in [False,True]:
                tag=1 if not a else (2 if b else (3 if c else 4))
                checks.append(f'sw_token(imports: {flag(a)},checked: {flag(b)},reopen: {flag(c)})!={tag}')
    return group('session',checks,['var s: FixedArray[u64,12]=fixed_new()','var dst: FixedArray[u8,8]=fixed_new()'])

def command_cases(rows):
    checks=[]
    for row in rows:
        if row[0]!='command':continue
        _,msg,line=row
        name=revision=''
        url=None
        switch=False
        ident=0
        if 'position' in msg:
            kind=1
            switch=msg['position']=='selection'
        elif 'edit_decision' in msg:
            kind=2
            ident=msg['edit_decision']['id']
            switch=msg['edit_decision']['accept']
        elif 'begin_replay' in msg:
            kind=3
            name,revision=msg['begin_replay'],msg['source_revision']
        elif 'finish_replay' in msg:
            kind,switch=4,msg['finish_replay']
        elif 'recover_edit' in msg:
            kind,name=5,msg['recover_edit']
        elif 'error' in msg:
            kind,name=6,msg['error']
        else:
            kind=7
            details=msg['reload_edit']
            name=details['slot']
            switch=details['baseline']
            revision=details.get('source_revision','')
            url=details.get('url')
        n=len(line.encode())
        args=f'kind: {kind},flag: {flag(switch)},id: {ident},name: {literal(name)},revision: {literal(revision)},url: {literal(url or "")},has_url: {flag(url is not None)}'
        checks.append(f'sw_command({args},edit dst: dst.as_mut_slice().take_mut({n}))!={n}')
        checks.append(f'not dst.as_slice().eq_at(0,{literal(line)})')
        checks.append(f'sw_command({args},edit dst: dst.as_mut_slice().take_mut({n-1})) != -1')
    for k in (0,8):
        checks.append(f'sw_command(kind: {k},flag: false,id: 0,name: b"",revision: b"",url: b"",has_url: false,edit dst: dst.as_mut_slice()) != -2')
    return group('commands',checks,['var dst: FixedArray[u8,256]=fixed_new()'])

def adopt_cases():
    checks=[]
    for action,ops in enumerate([[12],[1,5,6,10,11],[2,5,7,10,11],[3,4,5,7,8,9,10,11],[]]):
        transitions=dict(zip([0]+ops,ops+[0]))
        for last in range(14):
            checks.append(f'sw_adopt(action: {action},last: {last})!={transitions.get(last,0)}')
    for i in range(4,8):
        for j in range(4,8):
            checks.append(f'sw_attach(request: {i},answer: {j})!={flag(i==j and i in [5,6])}')
    for bits in range(16):
        held,offering,opened,ok=[bool(bits & 1<<i) for i in range(4)]
        if not opened:
            op=0 if not offering else 1 if not ok else 2 if not held else 0
            checks.append(f'sw_cleanup(issued: {flag(offering)},ok: {flag(ok)},held: {flag(held)})!={op}')
        op=(0 if offering else 1) if held else (2 if opened and ok else 0)
        checks.append(f'sw_after(held: {flag(held)},offering: {flag(offering)},opened: {flag(opened)},ok: {flag(ok)})!={op}')
    return group('adopt',checks)

def receive_cases(rows):
    checks=[]
    for row in rows:
        if row[0]=='fields':
            _,s,expected=row
            checks.append(f'sw_fields(s: {literal(s)},edit fields: words.as_mut_slice())!={flag(expected is not None)}')
            checks.extend(f'words[{i}]!={word}' for i,word in enumerate(expected or []))
        if row[0]=='chunk':
            _,prev,chunk,n,result=row
            if 'Err' in result:
                assert n==0 and result['Err']=='Host reply exceeds 16 MiB.'
                tag=2
            else:
                assert n==result['Ok']
                tag=3 if not n and not prev else 1 if not n or '\n' in chunk else 0
            checks.append(f'sw_chunk(previous: {prev},chunk: {literal(chunk)},status: 0)!={(tag<<32)+n}')
    checks+=['sw_fields(s: b"null",edit fields: words.as_mut_slice().take_mut(14))',
             'sw_chunk(previous: 0,chunk: b"",status: 1)!=17179869184',
             'sw_chunk(previous: 0,chunk: b"",status: 2)!=21474836480']
    return group('receive',checks,['var words: FixedArray[u32,15]=fixed_new()'])

def restart_cases(rows):
    checks=[]
    for row in rows:
        if row[0]=='restart':
            assert row[1]=={'Ok':None} and row[2]=={'applied':4,'presented':2}
            port=int(row[3].split(':')[1])
            checks.append(f'sw_resource(port: {port},edit dst: dst.as_mut_slice())!={len(row[3])} or not dst.as_slice().eq_at(0,{literal(row[3])})')
            checks.append(f'sw_listener(resource: {literal(row[3])},live: b"port:65531",held: b"")!=2')
    assert checks
    for status in (True,False):
        for last in range(8):
            want=1 if last==0 else 7 if not status or last==7 else 0 if last==6 else last+1
            checks.append(f'sw_restart(last: {last},ok: {flag(status)})!={want}')
        for has in (True,False):
            want=0 if not status else 2 if has else 1
            checks.append(f'sw_resume(pending: {flag(status)},publication: {flag(has)})!={want}')
    checks+=['sw_listener(resource: b"port:1",live: b"port:1",held: b"port:1")!=0',
             'sw_listener(resource: b"port:1",live: b"port:2",held: b"port:1")!=1',
             'sw_resource(port: 18446744073709551615,edit dst: dst.as_mut_slice())!=25',
             'not dst.as_slice().eq_at(0,b"port:18446744073709551615")',
             'sw_resource(port: 18446744073709551615,edit dst: dst.as_mut_slice().take_mut(24)) != -1']
    return group('restart',checks,['var dst: FixedArray[u8,25]=fixed_new()'])

def shift_cases(rows):
    out=[]
    for row in rows:
        if row[0]!='shift': continue
        _,before,after,start,end,reverse,name,at,to,revision,a,b,ok,x,y,new=row
        data=name+revision
        # Each invocation begins with a fresh borrowed place and revision.
        lines=[f'if not ses_shift_new(before: {literal(before)},after: {literal(after)},edit revisions: rev.as_mut_slice(),edit delta: delta.as_mut_slice()): return false',
               f'if not rev.as_slice().eq_at(0,{literal(a+b)}): return false']
        lines+=[f'place[{i}]={v}' for i,v in enumerate([0,len(name),len(name),len(revision),at,to,0])]
        lines.append(f'if ses_shift_apply(file: b"app.contract",before: rev.as_slice().take(16),after: rev.as_slice().tail(16),start: {start},end: {end},delta: delta[0],reverse: {flag(reverse)},data: {literal(data)},edit rows: place.as_mut_slice())!={int(not ok)}: return false')
        lines.append(f'if place[4]!={x} or place[5]!={y}: return false')
        assert new==revision or new==(a if reverse else b)
        lines.append(f'if place[6]!={int(new!=revision)}: return false')
        out+=lines
    assert out
    return '\n'.join(['pub fn test_sw_shifts() -> bool:', '\tfacets no_gc, fuel',
        '\tvar rev: FixedArray[u8,32]=fixed_new()','\tvar delta: FixedArray[i64,1]=fixed_new()',
        '\tvar place: FixedArray[u32,7]=fixed_new()']+['\t'+line for line in out]+['\treturn true',''])

def restore_cases(rows):
    checks=[]
    workspace=['var lines: FixedArray[u32,48]=fixed_new()',
               'var words: FixedArray[u32,128]=fixed_new()',
               'var tmp: FixedArray[u8,512]=fixed_new()',
               'var packet: FixedArray[u8,512]=fixed_new()',
               'var heads: FixedArray[u32,17]=fixed_new()',
               'var slots: FixedArray[u32,64]=fixed_new()',
               'var dst: FixedArray[u8,64]=fixed_new()']
    def call(text,name,expected,short='',size=0):
        args=[]
        for field in ('lines','words','tmp','packet','heads','rows','dst'):
            buf='slots' if field=='rows' else field
            take=f'.take_mut({size})' if short==field else ''
            args.append(f'edit {field}: {buf}.as_mut_slice(){take}')
        checks.append(f'sw_restore(text: {literal(text)},roles: b"",name: {literal(name)},'+','.join(args)+f')!={expected}')
    for row in rows:
        if row[0]!='restore':continue
        _,text,name,answer=row
        checks.append(f'sw_restore_lines(text: {literal(text)})!={sum(1 for s in text.splitlines() if s.strip())}')
        call(text,name,-1 if answer is None else len(answer.encode()))
        if answer is not None:
            checks.append(f'not dst.as_slice().eq_at(0,{literal(answer)})')
    text='forma s\ntheme\n  x = 1\n'
    for field in ('lines','words','tmp','packet','heads','rows','dst'):
        call(text,'x',-2,field)
    call(text,'x',1,'dst',1)
    call(text,'n'*96,-2,'tmp',48)
    call(text,'n'*96,-1)
    call('malformed','x',-1,'heads')
    call(b'\xff','x',-1)
    return group('restore',checks,workspace)
