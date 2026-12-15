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
