import struct,os,pathlib
s=pathlib.Path(os.environ['S'])
with open(s/'faultsv.lsrk','w') as f:
 for name in ('masks','generated'):f.write(pathlib.Path(name+'.lsrk').read_text())
 f.write('''
fn sf_equal(dst: Slice[u32], n: u32, want: Slice[u8]) -> bool:
	facets no_gc, fuel
	if n*4!=want.len or dst[n]!=99: return false
	for j in 0..<n:
		if dst[j]!=want.read_u32_le(4*j): return false
	return true
''')
 for i,line in enumerate(open(s/'fvec.txt')):
  kind,first,*vs=line.split()
  fn=f'sf_masks(sectors: {first}'
  if kind=='script':fn=f'sf_generated(seed: {first},count: {vs.pop(0)}'
  data=''.join('\\x%02x'%b for v in vs for b in struct.pack('<I',int(v)))
  f.write(f'''
pub fn test_sf_vector_{i}() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u32, 160]=fixed_new()
	dst[{len(vs)}]=99
	let n={fn},edit dst: dst.as_mut_slice())
	return sf_equal(dst: dst.as_slice(),n: n,want: b"{data}")
''')
