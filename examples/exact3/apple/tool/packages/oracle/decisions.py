def replay(i,name,data,want,literal):
    m=data[0]
    body=f"pub fn test_at_{i}() -> bool:\n\tfacets fuel\n"
    def bit(x):return str(bool(x)).lower()
    if name=="walk":
        n=len(want)-2
        call=f"at_discover_swift_sources(generation: 1, s: log, edit req: r.as_mut_slice(), edit dst: b.as_mut_slice()"
        body+=f"""	var r: FixedArray[u64,8]=fixed_new()
	var b: FixedArray[u8,{n+1}]=fixed_new()
	let log={literal(data[1:])}
	b[0]=71
"""
        if n: body+=f"	if {call}.take_mut({n-1}))!= -{n} or b[0]!=71: return false\n"
        return body+f"""	b[{n}]=81
	if {call}.take_mut({n}))!={n} or b[{n}]!=81: return false
	if r[0]!=1 or r[1]!={want[1]} or r[2]!=0 or (r[7]!=0)!={bit(want[0])}: return false
	return b.as_slice().eq_at(0,{literal(want[2:])})
"""
    if name=="flags":
        p=m&1
        l=(m>>1)&1
        return body+f"""	if at_packages_selected(providers: {p}, legacy: {l})!={bit(want[0])}: return false
	if at_packages_local_views({m>>3})!={bit(want[1])}: return false
	return at_packages_can_reuse(providers: {p}, legacy: {l}, root: {bit(m&4)})=={bit(want[2])}
"""
    if name=="version":
        body+=f"""	var v: FixedArray[u32,3]=fixed_new()
	v[0]=7
	let ok=at_packages_version(s: {literal(data[1:])}, edit dst: v.as_mut_slice())
"""
        if not want:return body+"\treturn not ok and v[0]==7\n"
        import struct
        a,b,c=struct.unpack('<III',want)
        return body+f"\treturn ok and v[0]=={a} and v[1]=={b} and v[2]=={c}\n"
    if name=="has_local":
        return body+f"\treturn at_packages_has_local({literal(data[1:])})=={want[0]}\n"
    if name=="select":
        return body+f"""	var dst: FixedArray[u8,160]=fixed_new()
	let n=at_packages_select(selected: {bit(m&4)}, canvas: {bit(m&1)}, resident: {bit(m&2)}, edit dst: dst.as_mut_slice())
	return n=={len(want)} and dst.as_slice().eq_at(0,{literal(want)})
"""
    if name=="graph":
        buf=f"\tvar b: FixedArray[u8,{len(want)+1}]=fixed_new()\n"
        if m==2:
            call=f"at_packages_link(s: {literal(data[1:])}, edit dst: b.as_mut_slice())"
        else:
            size=int.from_bytes(data[1:5],"little")
            buf+="\tvar off: FixedArray[u32,1]=fixed_new()\n"
            call=f"at_packages_sdk_select(store: {literal(data[5+size:])}, path: {literal(data[5:5+size])}, edit dst: b.as_mut_slice(), edit duplicate: off.as_mut_slice())"
            if m==1:
                pos=data[5+size:].index(b"/b/Map.framework")-4
                return body+buf+f"\treturn {call}== -1 and off[0]=={pos} and b[0]==0\n"
        return body+buf+f"\treturn {call}=={len(want)} and b.as_slice().eq_at(0,{literal(want)})\n"
    if name=="manifest":
        body+="\tvar b: FixedArray[u8,1024]=fixed_new()\n"
        call=f"at_packages_sdk_build(s: {literal(data[1:])}, edit dst: b.as_mut_slice())"
        if want.startswith(b"invalid"):return body+f"\treturn {call}== -1\n"
        if want.startswith(b"unsupported"):return body+f"\treturn {call}== -2\n"
        return body+f"\treturn {call}=={len(want)} and b.as_slice().eq_at(0,{literal(want)})\n"
