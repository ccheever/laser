def case(kind,a):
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
    raise ValueError(kind)
