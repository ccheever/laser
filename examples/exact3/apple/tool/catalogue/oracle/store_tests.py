"""Check catalogue files against captured pinned Rust results."""
from recipe_tests import literal


def case(i,r):
    kind=r['store']
    prefix=f"pub fn test_at_store_{kind}_{i}() -> bool:\n\tfacets fuel\n"
    if kind=="path":
        root, name, want = (r[s].encode() for s in ("root","name","lock"))
        n = len(want)
        return prefix+f"""	let key={literal(name)}
	let path={literal(root)}
	var reply: FixedArray[u8, {n+1}]=fixed_new()
	if at_store_entry_key(name: key)!={str(r["valid"]).lower()}: return false
	for j in 0..<{n+1}: reply[j]=11
	for j in 0..<{n}:
		if at_store_build_lock(root: path, key:, edit dst: reply.as_mut_slice().take_mut(j))!=-{n}: return false
	for j in 0..<{n+1}:
		if reply[j]!=11: return false
	if at_store_build_lock(root: path, key:, edit dst: reply.as_mut_slice().take_mut({n}))!={n}: return false
	return reply.as_slice().eq_at(0,{literal(want)}) and reply[{n}]==11
"""
    if kind=="check":
        key = r["key"].encode()
        rec = bytes(r["record"])
        sha = r["sha"].encode()
        # Intermediate request order, including the matching-key case
        # with a missing separator, is observable through a failed read.
        first = rec.partition(b"\n")[0]
        state = 2 if r["record_status"]==1 and first==key else r["result"]
        return prefix+f"""	let key={literal(key)}
	let rec={literal(rec)}
	let sha={literal(sha)}
	if at_store_check(key:, record_status: 0, archive_status: 0, record_bytes: b"", digest: b"")!=1: return false
	if at_store_check(key:, record_status: {r["record_status"]}, archive_status: 0, record_bytes: rec, digest: b"")!={state}: return false
	if at_store_check(key:, record_status: {r["record_status"]}, archive_status: {r["archive_status"]}, record_bytes: rec, digest: sha)!={r["result"]}: return false
""" + (digest(bytes(r["archive"]),sha) if sha else "\treturn true\n")
    assert kind=="digest"
    return prefix+digest(r["length"],r["sha"].encode())


def digest(data,sha):
    n=data if isinstance(data,int) else len(data)
    size=max(1,min(n,131072))
    reply=[f"\tvar state: FixedArray[u32, 12]=fixed_new()",
         "\tvar last: FixedArray[u8, 65]=fixed_new()",
         "\tvar reply: FixedArray[u8, 65]=fixed_new()",
         "\tstate[11]=187\n\tlast[64]=245\n\treply[64]=91",
         "\tfor i in 0..<64: last[i]=255"]
    def run(op,part,size):
        code=2 if op==2 else 1
        reply.append(f"\tif at_store_digest(op: {op}, chunk: {part}, edit state: state.as_mut_slice().take_mut(11), edit tail_bytes: last.as_mut_slice().take_mut(64), edit dst: reply.as_mut_slice().take_mut(64))!={code}: return false")
        reply.append(f"\tif state[0]!={code} or state[1]!={size} or state[2]!=0: return false")
    run(0,'b""',0)
    if isinstance(data,int):
        reply.extend([f"\tvar bytes: FixedArray[u8, {size}]=fixed_new()",
                    f"\tfor j in 0..<{size}: bytes[j]=as_u8(j*37+11)"])
        if n>131072:
            for first in range(0,n,131072):
                end=min(n,first+131072)
                run(1,f"bytes.as_slice().take({end-first})",end)
        else:
            # Deliberately cross several padding and compression boundaries.
            start=0
            for end in sorted({x for x in (1,54,63,64,120,n) if x<=n and x}):
                run(1,f"bytes.as_slice().tail({start}).take({end-start})",end)
                start=end
    else:
        run(1,literal(data),n)
    run(2,'b""',n)
    reply.append(f"\treturn reply.as_slice().eq_at(0,{literal(sha)}) and state[11]==187 and last[64]==245 and reply[64]==91\n")
    return "\n".join(reply)


def boundaries():
    yield """pub fn test_at_store_bad_keys() -> bool:
	facets fuel
	var reply: FixedArray[u8, 70]=fixed_new()
	reply[0]=75
	if at_store_build_lock(root: b"r", key: b"", edit dst: reply.as_mut_slice())!=0: return false
	if at_store_build_lock(root: b"r", key: b"a", edit dst: reply.as_mut_slice())!=0: return false
	if at_store_check(key: b"key", record_status: 1, archive_status: 1, record_bytes: b"key", digest: reply.as_slice().take(63))!=4: return false
	if at_store_check(key: b"key", record_status: 1, archive_status: 1, record_bytes: b"key", digest: reply.as_slice().take(65))!=4: return false
	return reply[0]==75
"""
    lines=["pub fn test_at_store_bad_digest() -> bool:", "\tfacets fuel",
           "\tvar state: FixedArray[u32, 11]=fixed_new()",
           "\tvar last: FixedArray[u8, 64]=fixed_new()",
           "\tvar dst: FixedArray[u8, 64]=fixed_new()",
           "\tvar large: FixedArray[u8, 131073]=fixed_new()",
           "\tdst[0]=122\n\tlast[0]=98\n\tstate[0]=2"]
    def run(op,chunk='b""',words=11,tail=64,size=64,want=0):
        lines.append(f"\tif at_store_digest(op: {op}, chunk: {chunk}, edit state: state.as_mut_slice().take_mut({words}), edit tail_bytes: last.as_mut_slice().take_mut({tail}), edit dst: dst.as_mut_slice().take_mut({size}))!={want}: return false")
    run(1,'b"a"')
    run(2)
    run(0,'b"a"')
    run(0,words=10)
    run(0,tail=63)
    lines.append("\tif state[0]!=2: return false")
    lines.append("\tstate[1]=8123\n\tstate[2]=4567")
    run(0,want=1)
    lines.append("\tif state[1]!=0 or state[2]!=0: return false")
    run(1)
    run(1,"large.as_slice()")
    run(2,'b"x"')
    run(2,size=63)
    run(3)
    lines.extend(["\tif state[0]!=1 or state[1]!=0 or state[2]!=0: return false",
                  "\tstate[1]=4294967295\n\tstate[2]=536870911"])
    run(1,'b"x"')
    lines.append("\tif dst[0]!=122 or last[0]!=98: return false")
    lines.append("\tstate[1]=4294967294")
    run(1,'b"x"',want=1)
    lines.append("\tif state[1]!=4294967295 or state[2]!=536870911 or last[62]!=120: return false")
    lines.append("\tstate[2]=1")
    run(1,'b"x"',want=1)
    lines.append("\treturn state[1]==0 and state[2]==2 and dst[0]==122\n")
    yield "\n".join(lines)
