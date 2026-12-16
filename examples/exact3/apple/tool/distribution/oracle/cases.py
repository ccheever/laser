def literal(data):
    if isinstance(data, str):
        data = data.encode()
    return 'b"' + ''.join(chr(b) if 32<=b<127 and b not in (34,92) else f'\\x{b:02x}' for b in data or []) + '"'

def flag(value):
    return str(bool(value)).lower()

def output(name,call,data):
    expected=literal(data)
    n=len(data.encode() if isinstance(data,str) else data)
    sep=", " if "(" in call and not call.endswith("(") else ""
    source=f"""
pub fn test_{name}() -> bool:
	var dst: FixedArray[u8,{max(n,1)}]=fixed_new()
	let count={call}{sep}edit dst: dst.as_mut_slice())
	if count!={n} or not dst.as_slice().eq_at(0,{expected}): return false
"""
    if n>1:
        source+=f"""	var short: FixedArray[u8,{n-1}]=fixed_new()
	short[0]=91
	let credit={call}{sep}edit dst: short.as_mut_slice())
	if credit!=-{n} or short[0]!=91: return false
"""
    return source+"	return true\n"

def private(data):
    for i,(_,callback,header,sources) in enumerate(data["choices"]):
        for part,answer in enumerate([header,*[sources[0] if sources else ""],callback or "",""]):
            yield output(f"choice_{i}_{part}",f"at_auth_prepare(present: {flag(callback!=None)}, part: {part}, callback: {literal(callback)}",answer)
    for i,(callback,expected) in enumerate(data["hooks"]):
        yield output(f"hook_{i}",f"at_auth_hooks(callback: {literal(callback)}",expected)
    yield output("delivery_header","at_delivery_header(",data["header"])
    for i,tag in enumerate(data["tags"]):
        yield f"""
pub fn test_tag_{i}() -> bool:
	return at_delivery_hooks(enabled: {flag(i&1)}, origin: {flag(i&2)}, account: {flag(i&4)}, probe: {flag(i&8)})=={tag}
"""
    for i,(unit,on,args) in enumerate(data["links"]):
        for sim in [False,True]:
            head=["aarch64-apple-ios"+("-sim" if sim else ""), unit]
            for slot,answer in enumerate((head+args+[""]) if on else [""]*10):
                yield output(f"link_{i}_{int(sim)}_{slot}", f'at_{unit}_link(enabled: {flag(on)}, simulator: {flag(sim)}, slot: {slot}, archive: {literal("dir/é.a")}',answer)
    yield """
pub fn test_invalid_text() -> bool:
	var dst: FixedArray[u8,16]=fixed_new()
	if at_auth_hooks(callback: b"\\xff", edit dst: dst.as_mut_slice())!=-1: return false
	if at_auth_prepare(present: true, part: 0, callback: b"\\xff", edit dst: dst.as_mut_slice())!=-1: return false
	return at_delivery_record(enabled: true, carrier: false, launch: false, name: b"\\xff", plan: b"", ibc: b"", exls: b"", edit dst: dst.as_mut_slice())==-1
"""
