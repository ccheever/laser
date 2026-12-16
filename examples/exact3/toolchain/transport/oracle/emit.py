def lit(value):
    if isinstance(value,str):value=value.encode()
    return 'b"'+''.join(f'\\x{x:02x}' for x in value)+'"'
def flag(x):return str(x).lower()
def check_case(row):
    kind,*args=row
    if kind=='parent':
        source,path,op,expected,limit=args
        return f'return xtc_parent_trial(source: {source},path: {lit(path)},expected: {lit(expected)},op: {op},limit: {limit})'
    if kind=='bad_name':
        k,key,error=args
        code,tag={1:('toolchain.commit-invalid',13),4:('toolchain.trust-invalid',14),6:('toolchain.hash-mismatch',15)}[k]
        assert error[0]==code
        return f'return xtc_bad_name(k: {k},value: {lit(key)},tag: {tag},expected: {lit(error[1])})'
    if kind=='changed':
        label,actual,observed,text=args
        assert actual!=8 or observed!=8
        return f'return xtc_changed(label: {lit(label)},actual: {actual},observed: {observed},expected: {lit(text)})'
    if kind=='attempt':
        optional,stop,ops,config,tag,text=args
        limits,redirects,flags=config or (0,0,0)
        return f'return xtc_attempt_trial(optional: {flag(optional)},events: {lit(ops)},stop: {stop},tag: {tag},timeouts: {limits},redirects: {redirects},flags: {flags},text: {lit(text)})'
    if kind=='pin':
        debug,pin,dev,probes,key,text=args
        return f'return xtc_pin_trial(debug: {flag(debug)},compiled: {flag(pin!=None)},dev: {flag(dev!=None)},pin: {lit(pin or "")},value: {lit(dev or "")},probes: {probes},expected: {lit(key or [])},text: {lit(text or "")})'
    if kind=='epoch':
        neg,secs,nanos,value,text=args
        return f'return xtc_time_trial(negative: {flag(neg)},whole: {secs},nanos: {nanos},value: {31 if value==None else value},text: {lit(text or "")})'
    if kind=='observe':
        debug,present,op,k,count,probes,text=args
        return f'return xtc_observe_trial(debug: {flag(debug)},present: {flag(present)},op: {lit(op)},kind: {lit(k)},count: {count},probes: {probes},text: {lit(text or "")})'
    if kind=='roots':
        url,mac,explicit,env,status,probes,read,tag,reason,remedy=args
        def presence(path):return 0 if path is None else 1 if not path else 2
        path,object,fix=read or ('','',remedy or '')
        if remedy:assert remedy==fix
        variable=0 if tag==0 else 1 if explicit!=None else 2
        return f'return xtc_roots_trial(url: {lit(url)},mac: {flag(mac)},path: {presence(explicit)},env: {presence(env)},probes: {probes},outcome: {status},tag: {tag},variable: {variable},file: {lit(path)},object: {lit(object)},remedy: {lit(fix)},reason: {lit(reason)})'
    if kind=='bundle':
        events,tag,text,detail=args
        assert len(text.encode())<330
        tape=bytearray()
        def event(op,state,n):tape.extend(bytes([op,state])+n.to_bytes(4,'little'))
        # The reference performs read_to_end with its own buffer growth.
        # Split uninterrupted stretches at our 64 KiB loan boundary.
        for op,state,n in events:
            if op==6 and tag in (0,5):event(5,int(tag==5),0)
            if op==2 and state==0:
                while n>65536:
                    event(2,0,65536)
                    n-=65536
            event(op,state,n)
        return f'return xtc_bundle_trial(tape: {lit(tape)},tag: {tag},detail: {lit(detail)},reason: {lit(text)})'
    if kind=='pem':
        raw,certs,error=args
        assert len(raw)<=256 and len(error or "")<512
        items=certs or []
        sizes=bytes(len(v) for v in items)
        data=b"".join(map(bytes,items))
        return f'return xtc_pem_trial(raw: {lit(raw)},sizes: {lit(sizes)},data: {lit(data)},error: {lit(error or "")})'
    if kind=='error':
        k,linux,file,general,display,dirs,tag,text,remedy=args
        return f'return xtc_http_error_trial(kind: {k},linux: {flag(linux)},file: {flag(file)},general: {lit(general)},display: {lit(display)},dirs: {lit(dirs)},tag: {tag},text: {lit(text)},fix: {lit(remedy or "")})'
    if kind=='ca':
        enable,a,b,probes,value=args
        return f'return xtc_ca_trial(enable: {flag(enable)},primary: {flag(a!=None)},fallback: {flag(b!=None)},probes: {probes},chosen: {0 if value==None else probes})'
    if kind=='route':
        k,remote,amount,status,op,limit,missing,bounds,exact,tag=args
        label=['head','','','trust','catalog','record','archive'][k]
        body=f'''var j: FixedArray[u64, 12]=fixed_new()
	var label: FixedArray[u8, 8]=fixed_new()
	label[7]=211
	var r: FixedArray[u64, 3]=fixed_new()
	let request=xtc_transport_route(action: 0,kind: {k},remote: {flag(remote)},exact: {flag(amount!=None)},amount: {amount or 0},edit label: label.as_mut_slice().take_mut(7),edit job: j.as_mut_slice(),reply: r.as_slice())
	if request!={op} or j[1]!=1: return false
	if label[7]!=211 or j[11]!={len(label)} or not label.as_slice().eq_at(0,{lit(label)}): return false
	'''
        for i,n in enumerate((limit,missing,bounds,exact),3):
            if n!=None:body+=f'if j[{i}]!={int(n)}: return false\n\t'
        return body+f'''let stale=xtc_transport_route(action: 1,kind: {k},remote: {flag(remote)},exact: {flag(amount!=None)},amount: {amount or 0},edit label: label.as_mut_slice().take_mut(7),edit job: j.as_mut_slice(),reply: r.as_slice())
	if stale!=255 or j[0]!={op}: return false
	r[0]=j[1]
	r[1]={status}
	r[2]={3 if status==0 else 0}
	let last=xtc_transport_route(action: 1,kind: {k},remote: {flag(remote)},exact: {flag(amount!=None)},amount: {amount or 0},edit label: label.as_mut_slice().take_mut(7),edit job: j.as_mut_slice(),reply: r.as_slice())
	return last==0 and j[2]=={tag}'''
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
    lines=['var buf: FixedArray[u8, 513]=fixed_new()','var m: FixedArray[u64, 83]=fixed_new()',f'if not {call}: return false']
    def field(at,value):
        lines.append(f'if not xtc_record_matches(buf: buf.as_slice(),meta: m.as_slice(),field: {at},expected: {lit(value)}): return false')
    if answer:
        value,tree,version,host,core,pins=answer
        lines.append(f'if m[70]!={len(pins)}: return false')
        for rank,name in enumerate(sorted(pins)):
            lines.append(f'if m[{71+rank}]!={10+5*parts.index(name)}: return false')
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
