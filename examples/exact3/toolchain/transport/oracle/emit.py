def lit(value):
    if isinstance(value,str):value=value.encode()
    return 'b"'+''.join(f'\\x{x:02x}' for x in value)+'"'
def flag(x):return str(x).lower()
def check_case(row):
    kind,*args=row
    if kind=='archives':
        usage,parts,at,fault,events,tag,text=args
        return f'return xtc_archives_trial(usage: {usage},parts: {parts},at: {at},fault: {fault},tape: {lit(events)},tag: {tag},text: {lit(text)})'
    if kind=='stage':
        size,directory,tag,error,text=args
        return f'return xtc_stage_trial(size: {size},directory: {flag(directory)},tag: {tag},error: {lit(error)},text: {lit(text)})'
    if kind=='deadline':
        mode,events,tag=args
        tape=bytes(b for row in events for b in row)
        return f'return xtc_deadline_trial(mode: {mode},tape: {lit(tape)},tag: {tag})'
    if kind=='record':return record_case(*args)
    if kind=='head':
        s,key,tag,h=args
        h=h or {}
        assert len(s)<=512
        fields=','.join(n+': '+lit(h.get(k,'')) for n,k in zip(
            ['target','commit','record','core','signature'],
            ['target','commit','record_sha256','core_sha256','signature']))
        return f'return xtc_head_trial(s: {lit(s)},key: {lit(key)},tag: {tag},seq: {h.get("sequence",0)},at: {h.get("signed_at",0)},{fields})'
    if kind=='read':
        name,absolute,size,limit,exact,tag,text=args
        path=lit('/obj' if absolute else 'obj')
        return f'return xtc_read_trial(path: {path},kind: {lit(name)},size: {size},limit: {limit},exact: {flag(exact)},tag: {tag},text: {lit(text)})'
    if kind=='label':
        s,ok=args
        return f'return xtc_release_is_valid_semver_label({lit(s)})=={flag(ok)}'
    if kind=='origin':
        s,allow,ok=args
        return f'return xtc_http_validate_origin_url(base: {lit(s)},allow: {flag(allow)})=={flag(ok)}'
    if kind=='timeout':
        s,ms=args
        return f'return xtc_transport_timeout(present: {flag(s!=None)},value: {lit(s or "")})=={ms}'
    if kind=='response':
        status,headers,size,limit,tag,text=args
        tape=b''.join(bytes([len(h)])+bytes(h) for h in headers)
        return f'return xtc_http_trial(status: {status},headers: {lit(tape)},body: {size},limit: {limit},tag: {tag},text: {lit(text)})'
    if kind=='signature':
        data,text=args
        return f'''var b: FixedArray[u8, {len(text)+1}]=fixed_new()
	b[{len(text)}]=211
	var raw: FixedArray[u8, {len(data)+1}]=fixed_new()
	if not xtc_release_signature_hex(bytes: {lit(data)},edit dst: b.as_mut_slice().take_mut({len(text)})): return false
	if not xtc_wire_check(actual: b.as_slice(),expected: {lit(text)},length: {len(text)}): return false
	if not xtc_release_decode(s: {lit(text)},edit dst: raw.as_mut_slice().take_mut({len(data)})): return false
	return raw.as_slice().eq_at(0,{lit(data)})'''
    if kind=='message':
        seq,at,target,c,r,core,answer=args
        call=f'xtc_release_signed_message(sequence: {seq},signed_at: {at},target: {lit(target)},commit: {lit(c)},record: {lit(r)},core: {lit(core)},'
    else:
        k,value,answer,*tail=args
        call=f'xtc_transport_name(kind: {k},value: {lit(value)},'
    n=len((answer or '').encode())
    test=f'''var buf: FixedArray[u8, {n+1}]=fixed_new()
	buf[{n}]=211
	let n={call}edit dst: buf.as_mut_slice().take_mut({n}))
	if not xtc_wire_check(actual: buf.as_slice(),expected: {lit(answer or '')},length: n): return false
	'''
    if kind!='request':return test+'return true'
    want=tail[0]
    size=len(want.encode())
    return test+f'''var dst: FixedArray[u8, {size+1}]=fixed_new()
	dst[{size}]=211
	let len=xtc_transport_url(base: b"/distribution///",object: buf.as_slice().take({n}),edit dst: dst.as_mut_slice().take_mut({size}))
	return xtc_wire_check(actual: dst.as_slice(),expected: {lit(want)},length: len)'''

def record_case(s,commit,target,answer):
    assert len(s)<=512
    parts=['core','javascript','browser','web-motion','web-bake','ios-host','ios-dev-host','ios-sim-host','android-host','game-engine','managed-rust','debug-symbols']
    call=f'xtc_record_trial(s: {lit(s)},commit: {lit(commit)},target: {lit(target or "")},has_target: {flag(target!=None)},ok: {flag(answer!=None)},edit buf: buf.as_mut_slice(),edit meta: m.as_mut_slice())'
    lines=['var buf: FixedArray[u8, 513]=fixed_new()','var m: FixedArray[u64, 71]=fixed_new()',f'if not {call}: return false']
    def field(at,value):
        lines.append(f'if not xtc_record_matches(buf: buf.as_slice(),meta: m.as_slice(),field: {at},expected: {lit(value)}): return false')
    if answer:
        value,tree,version,host,core,pins=answer
        flags=int(tree!=None)+2*int(version!=None)
        lines.append(f'if m[8]!={flags}: return false')
        for i,text in enumerate([value,tree,version,host]):
            if text!=None:field(2*i,text)
        for i,name in enumerate(parts):
            at=10+5*i
            if i and name not in pins:
                lines.append(f'if m[{at+1}]!=0: return false')
                continue
            if i:field(at,name)
            h,n=core if not i else pins[name]
            field(at+2,h)
            lines.append(f'if m[{at+4}]!={n}: return false')
    return '\n\t'.join(lines+['return true'])
