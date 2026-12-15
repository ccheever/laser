def lit(data):
    if isinstance(data,str):data=data.encode()
    return 'b"'+''.join(f'\\x{b:02x}' for b in data or [])+'"'

def state(value):
    if value is None:return 0,0,lit([])
    n,h=value
    return (2 if h else 1),n,lit(h)

def check_case(row):
    k,*args=row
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
