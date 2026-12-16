"""Replay the closed Ordinary game's observations taken from the stock Sim."""
def ordinary(lines,literal):
    cases=[]
    for line in lines:
        if not line.startswith("ordinary "): continue
        _,first,next_word,blob,*trace=line.split(' ')
        size=len(blob)//2
        assert len(trace)==48
        test=f'''pub fn test_gc_content_ordinary_{size}() -> bool:
	facets no_gc, fuel
	var b: FixedArray[u8, {size+1}]=fixed_new()
	var t: FixedArray[u64, 48]=fixed_new()
	b[{size}]=123
	if gc_content_ordinary(setup: {literal(first)}, changed: {literal(next_word)}, edit blob: b.as_mut_slice().take_mut({size}), edit trace: t.as_mut_slice())!=1: return false
	if b[{size}]!=123 or not b.as_slice().eq_at(0,{literal(blob)}): return false
'''
        for i,word in enumerate(trace):
            test+=f'\tif t[{i}]!={word}: return false\n'
        cases.append(test+'\treturn true\n')
    assert len(cases)==4
    return cases

def registration(lines,literal):
    row,=[s for s in lines if s.startswith('registered ')]
    _,name,shape,hz,digest,*entries=row.split()
    assert len(entries)==8 and int(digest)!=0
    size=len(shape)//2
    test='''pub fn test_gc_content_registered() -> bool:
	facets no_gc, fuel
	var lists: FixedArray[u64, 8]=fixed_new()
	var settings: FixedArray[u64, 4]=fixed_new()
	var shape: FixedArray[u8, 32]=fixed_new()
'''
    for i,word in enumerate(entries):
        test+=f'\tlists[{i}]={word}\n'
    test+=f'''	let n=gc_content_registered(name: {literal(name)}, installed: lists.as_slice(), edit settings: settings.as_mut_slice(), edit shape: shape.as_mut_slice())
	if n!={size} or not shape.as_slice().eq_at(0, {literal(shape)}): return false
	return settings[0]=={hz} and settings[2]=={entries[0]} and settings[3]=={entries[4]}
'''
    return test
