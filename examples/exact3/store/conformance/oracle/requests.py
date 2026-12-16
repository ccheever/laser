def probe(name, lines):
    tests.append(f'pub fn test_{name}() -> bool:\n\tfacets no_gc, fuel\n\t'+'\n\t'.join(lines+['return true'])+'\n')
for name in ['buffer','script','edges','tape','stale','capacity','thresholds','wire']:
    probe(name,[f'if not sc_{name}_test(): return false'])
for tag,lo,hi in [(0,1,2),(1,3,5),(2,6,7),(3,8,9),(4,10,11),(5,12,13),(6,14,15),(8,16,21),(9,22,31)]:
    seq=[0]+([32] if tag==1 else [])+list(range(lo,hi+1))+[0]
    probe('call_'+str(tag),[f'if sc_request(tag: {tag}, previous: {a}, failed: false, index: {int(a==29)}, length: 1, seed: 0)!={b}: return false' for a,b in zip(seq,seq[1:])])
probe('failure',[
    'if sc_request(tag: 9, previous: 30, failed: false, index: 0, length: 0, seed: 1)!=0: return false',
    'if sc_request(tag: 1, previous: 3, failed: true, index: 0, length: 0, seed: 0)!=99: return false',
    'if sc_view(changed: false, before: true, after: true)!=0: return false',
    'if sc_view(changed: true, before: false, after: false)!=0: return false',
    'if sc_reply(model: false, actual: false, expected: b"", found: b"")!=1: return false',
    'if sc_reply(model: true, actual: false, expected: b"", found: b"")!=2: return false',
    'if sc_reply(model: true, actual: true, expected: b"a", found: b"b")!=3: return false',
    'if sc_reply(model: true, actual: true, expected: b"a", found: b"ab")!=3: return false',
    'if sc_reply(model: true, actual: true, expected: b"a", found: b"a")!=0: return false',
    'if sc_visitor(nested: true, completed: false, success: true, seen: 1, limit: 1)!=2: return false',
    'if sc_visitor(nested: true, completed: true, success: false, seen: 1, limit: 2)!=0: return false',
    'if sc_visitor(nested: false, completed: true, success: true, seen: 1, limit: 2)!=1: return false',
    'if sc_visitor(nested: true, completed: true, success: true, seen: 1, limit: 1)!=0: return false',
]+[f'if sc_target(epoch: 42, command: {i})!={n}: return false' for i,n in enumerate([42,43,2**64-1,41,0])])
probe('slices',['var m: FixedArray[u64, 3]=fixed_new()']+[
    f'if sc_maintenance(edit p: m.as_mut_slice(), op: {a}, reclaim: {b}, owed: {str(c).lower()})!={d}: return false'
    for a,b,c,d in [(0,0,False,1),(1,12,False,2),(2,0,True,3),(3,11,False,2),(2,0,True,3),(3,12,False,4),(1,0,False,2),(2,0,False,3),(3,0,False,0)]])
probe('output',['if not sc_output_test(): return false'])
probe('visitor_refusals',['if not sc_visitor_refusals(): return false'])
probe('credit_edges',['if not sc_credit_edges(): return false'])
probe('drive_boundaries',['if not sc_drive_boundaries(): return false'])
probe('byte_keys',['if not sc_byte_keys(): return false'])
probe('row_registry',['if not sc_row_registry(): return false'])
probe('phase_edges', [
    f'if sc_request(tag: 2, previous: {p}, failed: false, index: 0, length: 0, seed: 0)!={n}: return false'
    for p,n in [(5,99),(6,7),(7,0),(8,99)]])
probe('owed_limit', ['var m: FixedArray[u64, 3]=fixed_new()',
    'if sc_maintenance(edit p: m.as_mut_slice(), op: 1, reclaim: 3, owed: false)!=2: return false']+[
    f'if sc_maintenance(edit p: m.as_mut_slice(), op: {op}, reclaim: 3, owed: true)!={answer}: return false'
    for i in range(10) for op,answer in [(2,3),(3,2 if i<9 else 5)]])
probe('snapshot_shape', [
    'var short: FixedArray[u8, 2]=fixed_new()',
    'var exact: FixedArray[u8, 3]=fixed_new()',
    'var long: FixedArray[u8, 4]=fixed_new()']+[
    f'if sc_snapshot(after: false, data: b"{data}", edit dst: {dst}.as_mut_slice()): return false'
    for data,dst in [('abcdef','exact'),('abcdefgh','exact'),('abcdefg','short'),('abcdefg','long')]])
probe('empty_row',['if not sc_empty_row(): return false'])
# The adapter cannot produce both equality flags with changed=true.
# Exercise that input too, to pin the ABI's branch order (audit C3).
probe('view_order', [
    f'if sc_view(changed: {ch}, before: {b}, after: {a})!={want}: return false'.lower()
    for ch in [False, True] for b in [False, True] for a in [False, True]
    for want in [0 if not ch else 2 if a else int(b)]])
probe('registry_loan', [
    f'if sc_loan(used: {used}, added: {added})!={want}: return false'
    for used,added,want in [(0,0,0),(0,1,1),(4294967293,1,4294967294),
        (4294967293,2,4294967295),(4294967293,3,4294967295),
        (4294967295,0,4294967295),(4294967295,4294967295,4294967295)]])
