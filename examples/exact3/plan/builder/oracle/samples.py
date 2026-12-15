"""One original before/argument/result/after tuple per method on all arms."""
def cases(path):
    data=path.read_bytes()
    pos=0
    def take(size):
        nonlocal pos
        start=pos
        pos+=size
        assert pos<=len(data)
        return data[start:pos]
    def word():
        return int.from_bytes(take(4),'little')
    def blob():
        return take(word())
    while pos<len(data):
        yield take(1)[0],blob(),word(),word(),blob(),blob()

def samples(folder,literal):
    selected={}
    for path in sorted(folder.glob('*/*.builder')):
        for row in cases(path):
            selected.setdefault(row[0],row)
    assert len(selected)==12
    for op,(tag,arg,index,length,before,after) in sorted(selected.items()):
        yield f"""
pub fn test_plan_builder_observation_{op}() -> bool:
	facets no_gc, fuel
	var image: FixedArray[u8,2048]=fixed_new()
	var result: FixedArray[u32,3]=fixed_new()
	let ok=plan_builder_step(op: {tag}, arg: {literal(arg)}, before: {literal(before)}, edit image: image.as_mut_slice(), edit result: result.as_mut_slice())
	if ok!=0 or result[0]!={index} or result[1]!={length} or result[2]!={len(after)}: return false
	return image.as_slice().eq_at(0,{literal(after)})
"""
