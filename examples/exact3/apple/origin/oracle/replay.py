def octets(hexstr):
    if hexstr=='-': return 'b""'
    return 'b"'+''.join(f'\\x{x:02x}' for x in bytes.fromhex(hexstr))+'"'

def same_float(word,bits):
    if (int(bits)&0x7fffffffffffffff)>0x7ff0000000000000:
        return f'(f64_from_bits({word})!=f64_from_bits({word}))'
    return f'{word}=={bits}'

def case(kind,a):
    if kind=='remaining':
        return f'return ao_remaining(future: true, seconds: {a[0]}, nanos: {a[1]})=={a[2]}'
    if kind=='path':
        raw,out=a
        n=len(out)//2
        return f'''var dst: FixedArray[u8,{max(n,1)}]=fixed_new()
\tif ao_path(src: {octets(raw)}, edit dst: dst.as_mut_slice())!={n}: return false
\treturn dst.as_slice().eq_at(0,{octets(out)})'''
    if kind=='diagnostic':
        code,bits,a,b,expected=a
        n=len(expected)//2
        return f'''facets fuel
\tvar dst: FixedArray[u8,{n}]=fixed_new()
\tif ao_diagnostic(code: {code}, bits: {bits}, first: {octets(a)}, second: {octets(b)}, edit dst: dst.as_mut_slice().take_mut(0))!={n}: return false
\tif ao_diagnostic(code: {code}, bits: {bits}, first: {octets(a)}, second: {octets(b)}, edit dst: dst.as_mut_slice())!={n}: return false
\treturn dst.as_slice().eq_at(0,{octets(expected)})'''
    if kind=='admission':
        projected,valid,calls,failure=a
        return f'''var stage: u32=0
\tvar count: u32=0
\tfor i in 0..<6:
\t\tlet ok=(stage!=2 or {valid}) and stage!=4
\t\tstage=ao_collection(projected: {projected}, stage:, ok:)
\t\tif stage==1: count+=1
\t\tif stage>=7: break
\treturn stage=={failure} and count=={calls}'''
    if kind=='partition':
        prefix=f'ao_partition(app: {octets(a[0])}, name: {octets(a[1])}, upper: '
        return f'return {prefix}false)=={a[2]} and {prefix}true)=={a[3]}'
    if kind=='binding': return f'return ao_bind(bits: {a[0]}, timer: {a[1]})=={a[2]}'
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
        lines.append(f'return state[0]=={calls} and state[1]=={slot} and {same_float("state[3]",mid)}')
        return '\n\t'.join(lines)
    if kind=='wall':
        return 'return '+same_float(f'f64_to_bits(ao_wall(seconds: f64_from_bits({a[0]}), elapsed: f64_from_bits({a[1]})))',a[2])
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
    if kind=='read':
        n=0 if a[0]=='-' else len(a[0])//2
        return f'let result=ao_read({octets(a[0])})\n\treturn result=={a[1]} and (result=={n})=={a[2]}'
    if kind=='scheme':
        pred=f'ao_scheme({octets(a[0])})=={a[1]}'
        if a[1]=='false':
            assert a[0]==a[2]
            return 'return '+pred
        size=0 if a[2]=='-' else len(a[2])//2
        return f'''var words: FixedArray[u32,1024]=fixed_new()
\tvar dst: FixedArray[u8,128]=fixed_new()
\tlet n=ea_location_of(raw: {octets(a[0])}, edit arena: words.as_mut_slice(), edit dst: dst.as_mut_slice())
\treturn {pred} and n=={size} and dst.as_slice().eq_at(0,{octets(a[2])})'''
    if kind=='route': return f'return (ao_route(tag: {a[0]}, timed: true, waiting: {a[1]})==1)=={a[2]}'
    if kind=='deadline':
        return f'''let base=ao_base(zero: f64_from_bits({a[0]}), offset: f64_from_bits({a[1]}))
\tlet at=ao_deadline(base:, due: f64_from_bits({a[2]}))
\tlet tol=ao_leeway(deadline: at, now: f64_from_bits({a[4]}), tolerance: f64_from_bits({a[3]}))
\treturn {same_float("f64_to_bits(at)",a[5])} and {same_float("f64_to_bits(tol)",a[6])}'''
    if kind=='scroll':
        return f'''var header: FixedArray[u64,10]=fixed_new()
\tvar dst: FixedArray[u8,64]=fixed_new()
\tlet status=ea_scroll(session: 5, generation: 7, revision: 4, node: 8, node_generation: 10, offset: {a[0]}, maximum: {a[1]}, completed: {a[2]}, edit value: dst.as_mut_slice(), edit header: header.as_mut_slice())
\treturn status==0 and header[6]=={a[3]} and header[7]=={a[4]} and header[9]=={len(a[5])//2} and dst.as_slice().eq_at(0,{octets(a[5])})'''
    if kind=='store':
        op,explicit,checked,result,expected=a
        return f'''let request=ao_directory(operation: {op}, explicit_epoch: {explicit}, admission: {checked})
\treturn ao_directory_result(request:, completion: {result})=={expected}'''
    if kind=='directory':
        # Only the carrier is in scope. The store supplies admission and epoch.
        checked,opened,count=a
        assert count=='1'
        return f'''let request=ao_directory(operation: 0, explicit_epoch: false, admission: {checked})
\tif (request==2)!={checked}: return false
\tif not {checked} and request!=1: return false
\tif {opened} and ao_directory(operation: 1, explicit_epoch: false, admission: false)!=4: return false
\treturn ao_directory_result(request:, completion: {0 if opened=='true' else 1})=={1 if opened=='true' else 2}'''
    raise ValueError(kind)
