import pathlib,struct,os
s=pathlib.Path(os.environ['S'])
def literal(b): return 'b"'+''.join('\\x%02x'%x for x in b)+'"'
def field(f):return f.read(struct.unpack('<I',f.read(4))[0])
with (s/'cuts.bin').open('rb') as f, (s/'cutv.lsrk').open('w') as out:
 out.write((s/'cut.lsrk').read_text())
 i=0
 while f.peek(1):
  root,src,expected=field(f),field(f),field(f)
  sampled,masked=struct.unpack('<II',f.read(8))
  i+=1
  if len(expected)>=1048576:continue
  out.write(f"""
pub fn test_sf_cuts_{i}() -> bool:
	facets no_gc, fuel
	var counts: FixedArray[u32, 2]=fixed_new()
	counts[0]=2
	counts[1]=3
	var dst: FixedArray[u8, {1+len(expected)}]=fixed_new()
	dst[{len(expected)}]=77
	let want: Slice[u8]={literal(expected)}
	let n=sf_cut(root: {literal(root)},input: {literal(src)},edit counters: counts.as_mut_slice(),edit output: dst.as_mut_slice())
	if n!=want.len or dst[{len(expected)}]!=77 or counts[0]!={2+sampled} or counts[1]!={3+masked}: return false
	for j in 0..<want.len:
		if dst[j]!=want[j]: return false
	return true
""")
