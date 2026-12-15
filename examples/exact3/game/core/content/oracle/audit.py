"""Rust answers to the independent review's boundary cases."""
from commands import arrays

def replay(lines):
    tests=[]
    numeric,=[line for line in lines if line.startswith("numeric_record ")]
    checks=[]
    for n,expected in enumerate(numeric.split()[1:]):
        checks.append(f'''	nodes[8]={n}
	if gc_authoring_description_numeric_kind(nodes: nodes.as_slice(), members: members.as_slice(), node: 1)!={expected}: return false
''')
    tests.append('''pub fn test_gc_content_record_arity() -> bool:
	var nodes: FixedArray[u64, 12]=fixed_new()
	var members: FixedArray[u64, 4]=fixed_new()
	nodes[1]=3
	nodes[6]=5
	nodes[9]=1
'''+''.join(checks)+'''	return true
''')
    for line in lines:
        if not line.startswith("due "): continue
        _,ticks,*answers=line.split(' ')
        words=ticks.split(',') if ticks else []
        case=f'pub fn test_gc_content_due_{len(words)}() -> bool:\n'
        case+=arrays(['ticks'],[words or ['0']])
        ticks_to_check=[0,4,5,6,2**64-1]
        assert len(answers)==len(ticks_to_check)
        for tick,value in zip(ticks_to_check,answers):
            case+=f'	if gc_content_position(ticks: ticks.as_slice().take({len(words)}), tick: {tick})!={value}: return false\n'
        tests.append(case+'	return true\n')
    guard,=[line for line in lines if line.startswith("bake_guard ")]
    _,found,expected,matched,code=guard.split()
    assert matched=='true' and code=='E0752'
    tests.append(f'''pub fn test_gc_content_asset_guard() -> bool:
	if gc_authoring_look_bake(found: {found}, expected: {found}, present: true, delivery: false)!=0: return false
	if gc_authoring_look_bake(found: {found}, expected: {expected}, present: true, delivery: false)!={int(code[1:])}: return false
	if gc_authoring_look_bake(found: {found}, expected: {expected}, present: false, delivery: false)!=0: return false
	return gc_authoring_look_bake(found: {found}, expected: {expected}, present: true, delivery: true)==0
''')
    assert len(tests)==5
    return tests
