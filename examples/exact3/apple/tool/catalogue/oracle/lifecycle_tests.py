"""Check all continuation edges, including failures after staging is armed."""
from recipe_tests import literal


def messages():
    for i,(kind,detail,want) in enumerate([
        (0,"","key\nnew"),
        (1,"e","Apple catalogue store at /p bypassed: e; using local builds"),
        (2,"","Apple catalogue entry /p is corrupt; rebuilding it"),
        (3,"e","check staged Apple archive /p: e"),
        (4,"","Apple archive key key differs for recipe /p: first old, second new; check the recipe's inputs and reproducibility"),
        (4,"e","Apple archive key key differs for recipe /p: first old, second new; cannot remove entry: e; check the recipe's inputs and reproducibility"),
        (5,"e","publish Apple catalogue /p: e"),
        (6,"e","write catalogue archive /p: e"),
        (7,"","invalid archive key"),
        (8,"","")]):
        n=len(want)
        call=f'at_store_message(kind: {kind}, path: b"/p", key: b"key", before: b"old", after: b"new", reason: b"{detail}", edit dst: dst.as_mut_slice().take_mut('
        lines=[f'pub fn test_at_store_message_{i}() -> bool:', '\tfacets fuel',
               f'\tvar dst: FixedArray[u8, {n+1}]=fixed_new()']
        if n:
            lines += [f'\tfor i in 0..<{n}:', '\t\tdst[i]=99',
                      f'\t\tif {call}i))!=-{n} or dst[i]!=99: return false']
        lines += [f'\tdst[{n}]=99',f'\tif {call}{n}))!={n} or dst[{n}]!=99: return false',
                  f'\treturn dst.as_slice().eq_at(0,{literal(want.encode())})\n']
        yield '\n'.join(lines)


def policy():
    yield """pub fn test_at_store_lifetime() -> bool:
	facets fuel
	var state: FixedArray[u64, 3]=fixed_new()
	state[0]=19
	state[1]=55
	var ticket: FixedArray[u32, 2]=fixed_new()
	var guard: FixedArray[u32, 1]=fixed_new()
	if at_store_publish(state: state.as_slice().take(2), step: 0, file: 1, ok: true, edit token: ticket.as_mut_slice())!=4: return false
	if at_store_publish(state: state.as_slice(), step: 0, file: 1, ok: true, edit token: ticket.as_mut_slice().take_mut(1))!=4: return false
	if at_store_publish(state: state.as_slice(), step: 3, file: 1, ok: true, edit token: ticket.as_mut_slice())!=4: return false
	if at_store_publish(state: state.as_slice(), step: 0, file: 1, ok: true, edit token: ticket.as_mut_slice())!=1: return false
	if ticket[0]!=19 or ticket[1]!=4294967295: return false
	if at_store_publish(state: state.as_slice(), step: 1, file: 1, ok: true, edit token: ticket.as_mut_slice())!=2: return false
	if at_store_publish(state: state.as_slice(), step: 2, file: 4294967295, ok: true, edit token: ticket.as_mut_slice())!=4: return false
	if at_store_publish(state: state.as_slice(), step: 2, file: 4294967294, ok: true, edit token: ticket.as_mut_slice())!=0: return false
	if ticket[0]!=19 or ticket[1]!=4294967294: return false
	if at_store_release(edit token: ticket.as_mut_slice().take_mut(1))!=4294967295: return false
	if at_store_release(edit token: ticket.as_mut_slice())!=4294967294: return false
	if ticket[0]!=19 or ticket[1]!=4294967295: return false
	for step in 1..<3:
		if at_store_publish(state: state.as_slice(), step:, file: 1, ok: false, edit token: ticket.as_mut_slice())!=3: return false
		if ticket[0]!=19 or ticket[1]!=4294967295: return false
	state[2]=1
	if at_store_publish(state: state.as_slice(), step: 0, file: 1, ok: true, edit token: ticket.as_mut_slice())!=0: return false
	if at_store_cleanup(edit guard: guard.as_mut_slice().take_mut(0), arm: true)!=4294967295: return false
	if at_store_cleanup(edit guard: guard.as_mut_slice(), arm: true)!=1 or guard[0]!=1: return false
	if at_store_cleanup(edit guard: guard.as_mut_slice(), arm: false)!=1: return false
	return guard[0]==4294967295 and at_store_cleanup(edit guard: guard.as_mut_slice(), arm: false)==4294967295
"""
    lines=["pub fn test_at_store_commit_edges() -> bool:", "\tfacets fuel",
           "\tvar state: FixedArray[u64, 3]=fixed_new()", "\tvar token: FixedArray[u32, 2]=fixed_new()",
           "\tstate[0]=11\n\tstate[1]=23\n\ttoken[0]=11\n\ttoken[1]=31"]
    def commit(step,want,ok=True,size=23,before="",after="abc",width=3,slots=2,hit=False):
        lines.append(f'\tif at_store_commit(state: state.as_slice().take({width}), token: token.as_slice().take({slots}), hit: {str(hit).lower()}, step: {step}, ok: {str(ok).lower()}, size: {size}, before: b"{before}", after: b"{after}")!={want}: return false')
    for step,want in enumerate([1,2,3,5,17,6,7,8,9,10,11,12,13,0,15,18]):
        commit(step,want)
    for step,want in enumerate([1,15,15,16,17,15,15,15,14,14,14,14,14,0,15,18]):
        commit(step,want,ok=False)
    for before,want in [("abc",0),("cba",4),("ab",4),("abcx",4),("a",4)]:
        commit(3,want,before=before)
    commit(0,18,width=2)
    commit(0,18,slots=1)
    commit(0,0,hit=True)
    commit(5,0,size=24)
    commit(5,6,size=22)
    lines.append("\ttoken[0]=0")
    commit(0,0)
    lines.append("\ttoken[0]=11\n\ttoken[1]=4294967295")
    commit(0,0)
    lines.append("\ttoken[1]=31\n\tstate[2]=1")
    for step in (0,1,3): commit(step,0)
    commit(3,4,before="x")
    commit(2,3)
    for step,answers in enumerate([(1,1),(2,2),(6,3),(5,4),(7,7),(6,6),(0,0)]):
        for answer,want in enumerate(answers):
            lines.append(f"\tif at_store_read(step: {step}, answer: {str(bool(answer)).lower()})!={want}: return false")
    lines.append("\treturn true\n")
    yield "\n".join(lines)
    lines=["pub fn test_at_store_restore_edges() -> bool:", "\tfacets fuel",
           "\tvar state: FixedArray[u64, 3]=fixed_new()", "\tvar token: FixedArray[u32, 2]=fixed_new()",
           "\tvar words: FixedArray[u32, 5]=fixed_new()", "\tstate[0]=27\n\ttoken[0]=27\n\ttoken[1]=42"]
    def restore(action,status=0,archive=5,valid=True,width=3,slots=2,size=5):
        cond="not " if valid else ""
        lines.append(f"\tif {cond}at_store_restore(state: state.as_slice().take({width}), token: token.as_slice().take({slots}), action: {action}, status: {status}, archive: {archive}, edit words: words.as_mut_slice().take_mut({size})): return false")
    for kw in [dict(size=4),dict(width=2),dict(slots=1),dict(width=0),dict(slots=0)]:
        restore(0,valid=False,**kw)
    restore(0)
    lines.append("\tif words[0]!=0 or words[1]!=1 or words[2]!=4294967295 or words[3]!=1 or words[4]!=0: return false")
    restore(0,valid=False)
    restore(2,valid=False)
    restore(1,2)
    lines.append("\tif words[0]!=0 or words[1]!=1 or words[2]!=4294967295 or words[3]!=4 or words[4]!=0: return false")
    restore(4)
    lines.append("\tif words[0]!=0 or words[1]!=1 or words[2]!=4294967295 or words[3]!=2: return false")
    restore(2,0,197)
    lines.append("\tif words[0]!=4294967295 or words[1]!=1 or words[2]!=197 or words[3]!=3 or words[4]!=0: return false")
    restore(3,1)
    lines.append("\tif words[0]!=4294967295 or words[1]!=1 or words[2]!=197 or words[3]!=0 or words[4]!=4: return false")
    restore(0,valid=False)
    lines.append("\twords[3]=5")
    restore(1,valid=False)
    lines.append("\twords[3]=0\n\twords[4]=0")
    restore(0,width=0,slots=0)
    lines.append("\tif words[0]!=0 or words[1]!=1 or words[2]!=4294967295 or words[3]!=2: return false")
    restore(2,1)
    lines.append("\treturn words[3]==0 and words[4]==3\n")
    yield "\n".join(lines)


def stream():
    lines=["pub fn test_at_store_stream_edges() -> bool:", "\tfacets fuel",
           "\tvar width: FixedArray[u32, 1]=fixed_new()"]
    for step,count,n,want in [(0,0,0,6),(0,0,1,1),(1,0,1,2),(2,0,1,3),(3,0,1,5),
                              (3,1,1,4),(3,131072,1,4),(3,131073,1,6),(4,9,1,3),(5,0,1,0),(6,0,1,6)]:
        lines.append(f"\tif at_store_stream(step: {step}, count: {count}, edit width: width.as_mut_slice().take_mut({n}))!={want}: return false")
    lines.append("\tif width[0]!=131072: return false")
    for key,want in [(b"",0),(b"x",0),(b"abc\x80",7),(b"\xed\xa0\x80",7),("л".encode(),0)]:
        lines.append(f"\tif at_store_key(key: {literal(key)})!={want}: return false")
    lines.append("\treturn true\n")
    yield "\n".join(lines)
