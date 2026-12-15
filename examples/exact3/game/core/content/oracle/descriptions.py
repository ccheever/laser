from commands import arrays

def replay(lines,literal):
    labels=['lists','columns','tools','nodes','members','names','assets']
    tests=[]
    for line in lines:
        if not line.startswith('description '):
            continue
        _,fmt,hz,chance,*tables,text,digest,without,export=line.split(' ')
        assert len(tables)==len(labels)
        args=', '.join(f'{name}: {name}.as_slice()'+('' if table else '.take(0)') for name,table in zip(labels,tables))
        build=arrays(labels, [t.split(',') if t else ['0'] for t in tables])
        n=len(export)//2
        tests.append(f'''pub fn test_gc_content_description_{len(tests)}() -> bool:
{build}	let header=GcAuthoringDescription(format: {fmt}, hz: {hz}, chance: {chance})
	let text={literal(text)}
	var data: FixedArray[u8, {n-8}]=fixed_new()
	var dst: FixedArray[u8, {n}]=fixed_new()
	let size=gc_authoring_description_unchecked(header:, {args}, text:, keep_names: true, edit dst: data.as_mut_slice())
	if size!={n-8} or gc_authoring_description_digest(data.as_slice())!={digest}: return false
	if gc_authoring_description_export(encoded: data.as_slice(), edit dst: dst.as_mut_slice())!={n}: return false
	if not gc_content_same(a: dst.as_slice(), b: {literal(export)}): return false
	let short=gc_authoring_description_unchecked(header:, {args}, text:, keep_names: false, edit dst: data.as_mut_slice())
	if short==0 or gc_authoring_description_digest(data.as_slice().take(short))!={without}: return false
	return gc_authoring_description_digest_without_names(header:, {args}, text:, edit dst: data.as_mut_slice())=={without}
''')
    return tests

def eligible(lines):
    line,=[l for l in lines if l.startswith('eligibility ')]
    _,bad,twice,good=line.split()
    return f'''pub fn test_gc_content_listing() -> bool:
	var words: FixedArray[u64, 8]=fixed_new()
	words[0]=2
	words[2]=21474836480
	let bad=gc_authoring_describe(listing: words.as_slice().take(4), text: b"Extra")
	words[0]=4
	words[1]=1
	words[4]=4
	words[5]=1
	words[6]=21474836480
	let twice=gc_authoring_describe(listing: words.as_slice(), text: b"Extra")
	let good=gc_authoring_describe(listing: words.as_slice().take(4), text: b"Extra")
	return (bad.code==1)=={bad} and (twice.code==2)=={twice} and (good.code==0)=={good}
'''

def diagnostics(lines,literal):
    _,bad,first,duplicate,second=next(l for l in lines if l.startswith('listing_text ')).split()
    _,ident,content,normal=next(l for l in lines if l.startswith('resource_sorts ')).split()
    tests=[f'''pub fn test_gc_content_sort_registration() -> bool:
	var ids: FixedArray[u64, 2]=fixed_new()
	ids[1]={ident}
	return gc_content_resource_sort(ids: ids.as_slice(), id: {ident})=={content} and gc_content_resource_sort(ids: ids.as_slice().take(1), id: {ident})=={normal}
''']
    for role,record,path,error in [(2,'false',bad,first),(4,'true',duplicate,second)]:
        n=len(error)//2
        setup=''
        if role==4:
            setup=f'''	if not gc_content_list_entry(edit dst: entries.as_mut_slice().tail_mut(4), role: 4, record_shape: true, start: 0, size: {len(path)//2}, index: 1): return false
	if gc_content_eligible(listing: entries.as_slice().take(4), text:, edit dst: dst.as_mut_slice())!=0: return false
'''
        tests.append(f'''pub fn test_gc_content_listing_msg_{role}() -> bool:
	var entries: FixedArray[u64, 8]=fixed_new()
	var dst: FixedArray[u8, {n}]=fixed_new()
	let text={literal(path)}
	if gc_content_list_entry(edit dst: entries.as_mut_slice().take_mut(4), role: {role}, record_shape: {record}, start: 0, size: text.len, index: 0)!={record}: return false
{setup}	let listing=entries.as_slice().take({4 if role==2 else 8})
	if gc_content_eligible(listing:, text:, edit dst: dst.as_mut_slice().take_mut({n-1}))!=GC_CONTENT_NONE: return false
	if gc_content_eligible(listing:, text:, edit dst: dst.as_mut_slice())!={n}: return false
	return gc_content_same(a: dst.as_slice(), b: {literal(error)})
''')
    tests.append("""pub fn test_gc_content_listing_row_role() -> bool:
	var words: FixedArray[u64, 4]=fixed_new()
	var dst: FixedArray[u8, 160]=fixed_new()
	if gc_content_list_entry(edit dst: words.as_mut_slice(), role: 3, record_shape: false, start: 1, size: 2, index: 4): return false
	if words[0]!=3 or words[1]!=0 or words[2]!=8589934593 or words[3]!=4: return false
	if gc_content_eligible(listing: words.as_slice(), text: b"xA", edit dst: dst.as_mut_slice())!=GC_CONTENT_NONE: return false
	let n=gc_content_eligible(listing: words.as_slice(), text: b"xAB", edit dst: dst.as_mut_slice())
	return n<160 and dst.as_slice().eq_at(0, b"`AB` is listed as a row type and is not a record")
""")
    return tests

def cursor(lines,literal):
    good=next(l.split()[1] for l in lines if l.startswith('part ') and l.endswith(' 0 2'))
    return f'''pub fn test_gc_content_private_cursor() -> bool:
	let bytes={literal(good)}
	var array: FixedArray[u64, 8]=fixed_new()
	var types: FixedArray[u64, 2]=fixed_new()
	types[1]=gd_fnv1a(b"Style")
	let ids=types.as_slice()
	let header=gc_content_part_unpack(bytes:, edit entries: array.as_mut_slice())
	var part=header
	if gc_content_part_next(edit part:, entries: array.as_slice().take(7), bytes:, ids:).action!=2: return false
	part.decoded=3
	if gc_content_part_next(edit part:, entries: array.as_slice(), bytes:, ids:).action!=2: return false
	part=header
	let first=gc_content_part_next(edit part:, entries: array.as_slice(), bytes:, ids:)
	if first.action!=1 or first.reader!=1 or first.first!=40 or first.count!=4 or first.name!=48 or first.size!=1: return false
	let second=gc_content_part_next(edit part:, entries: array.as_slice(), bytes:, ids:)
	if second.action!=1 or second.reader!=1 or part.decoded!=2: return false
	if gc_content_part_next(edit part:, entries: array.as_slice(), bytes:, ids:).action!=0: return false
	part=header
	if gc_content_part_next(edit part:, entries: array.as_slice(), bytes:, ids: ids.take(1)).action!=2: return false
	if gc_content_part_next(edit part:, entries: array.as_slice(), bytes:, ids:).action!=2: return false
	part=header
	if gc_content_part_next(edit part:, entries: array.as_slice(), bytes: bytes.take(39), ids:).action!=2: return false
	part=header
	if gc_content_part_next(edit part:, entries: array.as_slice(), bytes: bytes.take(43), ids:).action!=2: return false
	part=header
	if gc_content_part_next(edit part:, entries: array.as_slice(), bytes: bytes.take(47), ids:).action!=2: return false
	part=header
	if gc_content_part_next(edit part:, entries: array.as_slice(), bytes: bytes.take(48), ids:).action!=2: return false
	part=header
	return gc_content_part_next(edit part:, entries: array.as_slice(), bytes: bytes.take(49), ids:).action==1
'''

def scope():
    return '''pub fn test_gc_content_scope_modes() -> bool:
	var a: FixedArray[u64, 6]=fixed_new()
	a[0]=gd_fnv1a(b"Style")
	a[1]=gd_fnv1a(b"x")
	a[4]=4
	let rows=a.as_slice()
	for mode in 0..<3:
		let r=gc_content_scope(rows:, name: b"Style", key: b"x", keys: b"\\x01\\0\\0\\0x", mode:, delivery: false)
		if r.code!=0 or r.first!=0 or r.count!=4 or (r.dependency!=0)!=(mode!=2): return false
		let d=gc_content_scope(rows:, name: b"Style", key: b"x", keys: b"\\x01\\0\\0\\0x", mode:, delivery: true)
		if d.code!=0 or d.dependency!=0: return false
	return true
'''.replace('\\0','\\x00')
