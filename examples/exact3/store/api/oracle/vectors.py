import sys,pathlib
id=sys.argv[1]
def data(ext):
 return 'b"'+''.join('\\x%02x'%b for b in pathlib.Path(id+'.'+ext).read_bytes())+'"'
n=pathlib.Path(id+'.out').stat().st_size
print(f"""
pub fn test_{id}_rust_vectors() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u8, {n+256}]=fixed_new()
	var work: FixedArray[u8, 8192]=fixed_new()
	let input={data('in')}
	let expected={data('out')}
	let count={id}_replay(input:, edit dst: dst.as_mut_slice(), edit work: work.as_mut_slice())
	if count!=expected.len: return false
	for i in 0..<expected.len:
		if dst.at(i)!=expected[i]: return false
	return true""")
