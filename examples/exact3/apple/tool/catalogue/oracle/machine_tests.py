"""Replay the environment reads as well as the byte-exact cache location."""
from recipe_tests import literal


def case(i,r):
    n=len(r["bytes"])+1
    cap=max(n,32)
    values=r["values"]
    lines=[f"pub fn test_at_store_machine_{i}() -> bool:", "\tfacets fuel",
           "\tvar job: FixedArray[u64, 20]=fixed_new()",
           "\tvar snapshot: FixedArray[u64, 20]=fixed_new()",
           "\tvar done: FixedArray[u64, 8]=fixed_new()",
           f"\tvar dst: FixedArray[u8, {cap+1}]=fixed_new()",
           "\tjob[0]=991"]
    for j,ident in enumerate(["cache","home","xdg"]):
        lines.append(f"\tlet {ident}={literal(bytes(values[j] or []))}")
    present=0
    for step,key in enumerate(r["requests"]+[None]):
        count=0 if step==0 else 8
        data=key.encode() if key else bytes([r["status"]]+r["bytes"])
        length=len(data)
        call=(f"at_store_machine(mac: {str(r['mac']).lower()}, cache:, home:, xdg:, "
              f"done: done.as_slice().take({count}), edit job: job.as_mut_slice(), edit dst: dst.as_mut_slice().take_mut(")
        lines.extend(["\tfor j in 0..<20: snapshot[j]=job[j]",
                      f"\tfor j in 0..<{length+1}: dst[j]=201",
                      f"\tfor j in 0..<{length}:",
                      f"\t\tif {call}j))!=-{length} or dst[j]!=201: return false",
                      "\t\tfor k in 0..<20:",
                      "\t\t\tif snapshot[k]!=job[k]: return false",
                      f"\tif {call}{length}))!={length} or dst[{length}]!=201: return false",
                      f"\tif not dst.as_slice().eq_at(0,{literal(data)}): return false",
                      f"\tif job[0]!=991 or job[6]!={present}: return false"])
        if key:
            pos=["EXACT_APPLE_CATALOGUE_CACHE","HOME","XDG_CACHE_HOME"].index(key)
            found=values[pos] is not None
            present|=int(found)<<pos
            for j,v in enumerate([991,step+1,24,pos+1,0,0,length,0]):
                lines.append(f"\tif job[{9+j}]!={v}: return false")
            lines.extend([f"\tif job[1]!={step+1} or job[2]!={pos+1} or job[3]!=24 or job[8]!=0: return false",
                          "\tfor j in 0..<4: done[j]=job[9+j]",
                          f"\tdone[4]={int(found)}\n\tdone[7]={len(values[pos] or [])}"])
    lines.extend([f"\tif job[3]!=0 or job[4]!={r['status']} or job[8]!=1 or job[11]!=0: return false",
                  f"\tif job[17]!=0 or job[18]!={r['limit']} or job[19]!=0: return false",
                  f"\treturn {call}{length}))==0\n"])
    return "\n".join(lines)


def boundaries():
    yield """pub fn test_at_store_advanced_generation() -> bool:
	facets fuel
	var job: FixedArray[u64, 20]=fixed_new()
	var dst: FixedArray[u8, 32]=fixed_new()
	var done: FixedArray[u64, 8]=fixed_new()
	job[0]=8
	job[1]=95
	job[8]=1
	if at_store_machine(mac: true, cache: b"", home: b"", xdg: b"", done: done.as_slice().take(0), edit job: job.as_mut_slice(), edit dst: dst.as_mut_slice())!=0: return false
	job[8]=0
	for i in 9..<17: job[i]=123
	if at_store_machine(mac: true, cache: b"", home: b"", xdg: b"", done: done.as_slice().take(0), edit job: job.as_mut_slice(), edit dst: dst.as_mut_slice())!=27: return false
	if job[1]!=96 or job[9]!=8 or job[10]!=96 or job[11]!=24 or job[12]!=1: return false
	return job[13]==0 and job[14]==0 and job[15]==27 and job[16]==0
"""
    yield """pub fn test_at_store_disable_once() -> bool:
	facets fuel
	var store: FixedArray[u64, 4]=fixed_new()
	store[2]=45
	store[3]=19
	if at_store_new(root: 4294967295, bytes: 31, edit dst: store.as_mut_slice()): return false
	if at_store_new(root: 5, bytes: 31, edit dst: store.as_mut_slice().take_mut(2)): return false
	if store[2]!=45 or store[0]!=0: return false
	if not at_store_new(root: 5, bytes: 31, edit dst: store.as_mut_slice().take_mut(3)): return false
	if store[0]!=5 or store[1]!=31 or store[2]!=0: return false
	if at_store_disable(edit store: store.as_mut_slice().take_mut(2)): return false
	if not at_store_disable(edit store: store.as_mut_slice().take_mut(3)): return false
	if at_store_disable(edit store: store.as_mut_slice()): return false
	if store[0]!=5 or store[1]!=31 or store[2]!=1 or store[3]!=19: return false
	store[0]=4294967295
	store[2]=0
	if at_store_disable(edit store: store.as_mut_slice()): return false
	store[0]=4294967296
	if at_store_disable(edit store: store.as_mut_slice()): return false
	store[0]=4294967294
	store[2]=2
	if at_store_disable(edit store: store.as_mut_slice()): return false
	if not at_store_new(root: 4294967294, bytes: 0xffffffffffffffff, edit dst: store.as_mut_slice()): return false
	if not at_store_disable(edit store: store.as_mut_slice()): return false
	return store[0]==4294967294 and store[1]==0xffffffffffffffff and store[2]==1 and store[3]==19
"""
    lines=["pub fn test_at_store_environment_protocol() -> bool:", "\tfacets fuel",
           "\tvar job: FixedArray[u64, 20]=fixed_new()", "\tvar dst: FixedArray[u8, 96]=fixed_new()",
           "\tvar done: FixedArray[u64, 9]=fixed_new()", "\tjob[0]=78"]
    def check(size=8,width=20,cache='b"/"',want="!=0",indent="\t"):
        lines.append(f'{indent}if at_store_machine(mac: true, cache: {cache}, home: b"", xdg: b"", done: done.as_slice().take({size}), edit job: job.as_mut_slice().take_mut({width}), edit dst: dst.as_mut_slice()){want}: return false')
    check(0,19)
    check(1)
    check(0,want="<=0")
    lines.extend(["\tfor i in 0..<4: done[i]=job[9+i]", "\tdone[4]=1\n\tdone[7]=1"])
    for size in [0,7,9]:
        check(size)
    lines.extend(["\tfor i in 0..<4:", "\t\tdone[i]+=1"])
    check(indent="\t\t")
    lines.extend(["\t\tdone[i]-=1", "\t\tif job[1]!=1 or job[2]!=1 or job[3]!=24 or job[6]!=0 or job[8]!=0: return false"])
    for k,v,restore in [(4,2,1),(4,0,1),(5,11,0),(7,0,1),(7,2,1)]:
        lines.append(f"\tdone[{k}]={v}")
        check()
        lines.append(f"\tdone[{k}]={restore}")
    lines.append("\tjob[2]=4")
    check()
    lines.append("\tjob[2]=1")
    check(want="!=2")
    lines.append("\treturn job[8]==1 and job[18]==8589934592\n")
    yield "\n".join(lines)
