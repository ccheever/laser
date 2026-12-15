def lit(data):
    if isinstance(data,str):data=data.encode()
    return 'b"'+''.join(f'\\x{b:02x}' for b in data or [])+'"'

def state(value):
    if value is None:return 0,0,lit([])
    n,h=value
    return (2 if h else 1),n,lit(h)

def check_case(row):
    k,*args=row
    if k=="scan":return scan_case(args)
    if k=='stage':
        flags,fail,trace,held,refused,error=args
        assert (not error and not refused) or error==['toolchain.io',f'injected failure at {fail}',None]
        return f'return xtc_test_stage(flags: {flags},cut: {fail},trace: {lit(trace)},held: {held},tag: {refused})'
    if k=='marker':
        kind,v,text=args
        return f'return xtc_test_marker(kind: {kind},v: {v},text: {lit(text)})'
    if k=='merge':
        ts,current,seq,h,expected,error=args
        a,b,c=state(current)
        x,y,z=state(expected)
        if error:assert error[0]=='toolchain.immutable-conflict' and not error[2]
        return (f'return xtc_test_merge(ts: {str(ts).lower()},before: {a},old: {b},digest: {c},seq: {seq},hash: {lit(h)},'
                f'after: {x},new_seq: {y},result: {z},reason: {lit(error[1] if error else "")})')
    assert k=='clock'
    head,now,prior,floor,live,words,error=args
    if error:assert error[0]=='toolchain.trust-refused' and not error[2]
    a,b,c=words or [72,73,74]
    return (f'return xtc_test_clock(head: {head},now: {now},prior: {prior or 0},floor: {floor},'
            f'present: {str(prior is not None).lower()},live: {str(live).lower()},a: {a},b: {b},c: {c},reason: {lit(error[1] if error else "")})')

def scan_case(args):
    kind,active,names,cut,gone,answer=args
    ops,versions,found,error=answer
    data=bytearray()
    for i,(op,name) in enumerate(ops,1):
        # The Rust adapter groups openat and Dir::read_from. After a
        # failed read Rust's Dir is dropped as part of the error exit.
        if op==6 or (op==3 and error and cut<i):continue
        status=1
        if op==1 and cut in (1,2):status=2
        elif op==2 and i!=cut and not name:status=0
        elif i==cut and op!=3:status=3 if gone and op==4 else 2
        at=names.index(name) if op==4 else 0
        payload=name if op==2 and status==1 else []
        data.extend([op,status,at,len(payload),*payload])
    if error:assert error[0]=='toolchain.io' and not error[2]
    raw=b''.join(v.to_bytes(8,'little') for v in versions)
    return (f'return xtc_test_scan(kind: {kind},active: {active},trace: {lit(data)},expected: {lit(raw)},'
            f'found: {str(found).lower()},tag: {int(error is not None)})')
