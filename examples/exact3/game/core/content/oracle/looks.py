def replay(lines,literal):
    tests=[]
    for line in lines:
        op,*f=line.split(' ')
        if op=='rows':
            n,a,b,c,x,y,keys=f
            body=f'return gc_content_rows_case(keys: {literal(keys)}, count: {n}, first: {a}, changed: {b}, steady: {c}, work: {x}, total: {y})'
        elif op=='collision':
            a,b,refused=f
            body=f'return gc_content_collision_case(a: b"{a}", b: b"{b}", refused: {refused})'
        elif op=='bake':
            desc,value=f
            body=f'return gc_content_bake_case(description: {desc}, value: {value})'
        elif op=='asset':
            found,expected,other,raw=f
            body=f'return gc_authoring_look_bake(found: {found}, expected: {expected}, present: true, delivery: false)==0 and gc_authoring_look_bake(found: {found}, expected: {other}, present: true, delivery: false)==752'
        elif op=='undeclared':
            body=f'''var rows: FixedArray[u64, 6]=fixed_new()
	rows[0]=gd_fnv1a(b"Extra")
	rows[1]=gd_fnv1a(b"written")
	let r=gc_global_out_look_row(rows: rows.as_slice(), name: b"Extra", key: b"written", keys: b"\\x05\\x00\\x00\\x00clear", delivery: false)
	return r.code=={int(f[0][1:])} and r.dependency==1'''
        elif op=='part':
            raw,expected,digest,code,decoded=f
            body=f'return gc_content_part_case(bytes: {literal(raw)}, expected: {expected}, digest: {digest}, code: {int(code.lstrip("E"))}, decoded: {decoded})'
        elif op=='malformed':
            raw,code,at=f
            body=f'let r=gc_look_part_decode({literal(raw)})\n\treturn r.code=={code} and r.at=={at}'
        else:
            continue
        tests.append(f'pub fn test_gc_content_{op}_{len(tests)}() -> bool:\n\t{body}\n')
    return tests


def errors(lines, literal):
    tests = []
    for line in lines:
        if not line.startswith("look_error "):
            continue
        _, label, text, wire, x, y = line.split()
        assert (x[0], y[0]) == {"E0751": ("t","o"), "E0752": ("n","n"),
                                "E0753": ("n","n"), "E0754": ("t","t")}[label]
        a, b = (int(x[1:]), int(y[1:])) if x[0]=="n" else (0,0)
        first, second = ("","") if x[0]=="n" else (x[1:],y[1:])
        size, length = len(text)//2, len(wire)//2
        args = f'code: {int(label[1:])}, first: {literal(first)}, second: {literal(second)}, a: {a}, b: {b}'
        tests.append(f'''pub fn test_gc_content_look_error_{len(tests)}() -> bool:
	facets fuel
	var message: FixedArray[u8, {size}]=fixed_new()
	var pool: FixedArray[u8, {size+length}]=fixed_new()
	let dst=message.as_mut_slice()
	let storage=pool.as_mut_slice()
	if gc_content_look_error({args}, edit dst: dst.take_mut({size-1}), edit storage:)!=0: return false
	if gc_content_look_error({args}, edit dst:, edit storage: storage.take_mut({size+length-1}))!=0: return false
	let result=gc_content_look_error({args}, edit dst:, edit storage:)
	if result!={(size<<32)|length}: return false
	return dst.eq_at(0, {literal(text)}) and storage.eq_at({size}, {literal(wire)})
''')
    assert len(tests) >= 9
    return tests
