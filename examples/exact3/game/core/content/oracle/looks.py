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
