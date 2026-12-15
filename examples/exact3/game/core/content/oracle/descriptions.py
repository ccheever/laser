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
	return short>0 and gc_authoring_description_digest(data.as_slice().take(short))=={without}
''')
    return tests
