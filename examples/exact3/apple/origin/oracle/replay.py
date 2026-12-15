def octets(hexstr):
    if hexstr=='-': return 'b""'
    return 'b"'+''.join(f'\\x{x:02x}' for x in bytes.fromhex(hexstr))+'"'

def case(kind,a):
    if kind=='partition':
        prefix=f'ao_partition(app: {octets(a[0])}, name: {octets(a[1])}, upper: '
        return f'return {prefix}false)=={a[2]} and {prefix}true)=={a[3]}'
    if kind=='registry': return f'return ao_registry(flags: {a[0]}, action: {a[1]})=={a[2]}'
    if kind=='start':
        return f'return ao_start(selected: {a[0]}, bound: {a[1]}, expected: {a[2]}, archive: {a[3]})=={a[4]}'

    if kind=='bracket':
        calls,slot,mid,*times=a
        lines=['var state: FixedArray[u64,4]=fixed_new()']
        for j in range(int(calls)):
            x,y=times[2*j:2*j+2]
            check='not ' if j+1<int(calls) else ''
            lines.append(f'if {check}ao_bracket(edit state: state.as_mut_slice(), before: f64_from_bits({x}), after: f64_from_bits({y})): return false')
        lines.append(f'return state[0]=={calls} and state[1]=={slot} and state[3]=={mid}')
        return '\n\t'.join(lines)
    if kind=='wall':
        return f'return f64_to_bits(ao_wall(seconds: f64_from_bits({a[0]}), elapsed: f64_from_bits({a[1]})))=={a[2]}'
    if kind=='zone': return f'return f64_to_bits(ao_zone({a[0]}))=={a[1]}'
    if kind=='retry':
        return f'return ao_retry(later: {a[0]}, busy: {a[1]})=={a[2]}'
    if kind=='message':
        n=len(a[1])//2
        return (f'var dst: FixedArray[u8,{n}]=fixed_new()\n\t'
                f'if ao_message(text: {octets(a[0])}, edit dst: dst.as_mut_slice())!={n}: return false\n\t'
                f'return dst.as_slice().eq_at(0,{octets(a[1])})')
    if kind=='attempt':
        lines=['var s: FixedArray[u32,1]=fixed_new()', 's[0]=3']
        for i,e in enumerate(a):
            if i and e=='1':
                lines.append('if ao_attempt(edit state: s.as_mut_slice(), event: 3)!=3: return false')
            event='3' if i and e=='2' else e
            lines.append(f'if ao_attempt(edit state: s.as_mut_slice(), event: {event})!={e} or s[0]!={e}: return false')
        return '\n\t'.join(lines+['return true'])
    raise ValueError(kind)
