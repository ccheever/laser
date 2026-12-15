"""Replay changes to Oracle prefixes, totals and nested finding text."""
import os,pathlib,struct
s=pathlib.Path(os.environ['S'])
def raw(b):return 'b"'+''.join('\\x%02x'%c for c in b)+'"'
def field(f):return f.read(struct.unpack('<I',f.read(4))[0])
seen=set()
counts=[0,0,0]
with (s/'observed.bin').open('rb') as f,(s/'observed.lsrk').open('w') as out,(s/'small.lsrk').open('w') as small:
 for dst in (out,small):dst.write((s/'cut.lsrk').read_text())
 while h:=f.read(1):
  tag=h[0]
  b,want=field(f),field(f)
  if (tag,b,want) in seen:continue
  seen.add((tag,b,want))
  counts[tag]+=1
  test=f'''
pub fn test_sf_observed_{len(seen)}() -> bool:
	facets no_gc, fuel
'''
  if tag==1:
   test+='\tvar coverage: FixedArray[u64, 8]=fixed_new()\n\tvar totals: FixedArray[u64, 4]=fixed_new()\n'
   for i,v in enumerate(struct.unpack('<8Q',b)):test+=f'\tcoverage[{i}]={v}\n'
   test+='\tif not sf_report(coverage: coverage.as_slice(),edit totals: totals.as_mut_slice()): return false\n'
   for i,v in enumerate(struct.unpack('<4Q',want)):test+=f'\tif totals[{i}]!={v}: return false\n'
   test+='\treturn true\n'
  else:
   test+=f'\tvar dst: FixedArray[u8, {len(want)+1}]=fixed_new()\n\tlet want: Slice[u8]={raw(want)}\n'
   if tag==0:
    test+=f'\tlet n=sf_include(input: {raw(b)},edit output: dst.as_mut_slice())\n'
   else:
    seed,rule=struct.unpack('<QB',b)
    _,site,paths,_=want.split()
    pt=site[6:]
    path=paths[8:]
    begin=want.index(b'point=')+6
    p=want.index(b'choices=')+8
    outer=path.split(b';')[0]
    q=p+len(outer)
    test+=f'''	var fields: FixedArray[u32, 6]=fixed_new()
	var seed: FixedArray[u64, 1]=fixed_new()
	if not sf_replay(line: want,edit fields: fields.as_mut_slice(),edit seed: seed.as_mut_slice()): return false
	if seed[0]!={seed}: return false
'''
    for i,v in enumerate([begin,begin+len(pt),p,q,q+int(b';' in path),p+len(path)]):test+=f'\tif fields[{i}]!={v}: return false\n'
    test+=f'\tlet n=sf_finding(seed: {seed},point: {raw(pt)},choices: {raw(path)},rule: {rule},edit output: dst.as_mut_slice())\n'
   test+='''	if n!=want.len: return false
	for j in 0..<want.len:
		if dst[j]!=want[j]: return false
	return true
'''
  out.write(test)
  if counts[tag]<=4:small.write(test)
print('generated vectors for prefixes, reports, findings',counts)
