"""Compare public directory outcomes, moving-host request counts and publication."""
import os,sys,pathlib
s=pathlib.Path(os.environ['S'])
stem=sys.argv[2] if len(sys.argv)>2 else 'images'
prefix='image' if stem=='images' else stem
limit=int(sys.argv[3]) if len(sys.argv)>3 else None
def literal(b): return 'b"'+''.join('\\x%02x'%c for c in b)+'"'
def sizes(f): return list(map(int,f.readline().split()))
with (s/sys.argv[1]/'images.bin').open('rb') as f, (s/(stem+'.lsrk')).open('w') as k:
 k.write((s/'full.lsrk').read_text())
 i=0
 while (row:=sizes(f)) and (limit is None or i<limit):
  mode,code,calls,n,length,count=row
  selector=f.read(64)
  answer=f.read(n)
  prior=f.read(length)
  names=data=slots=b''
  fields=[]
  for j in range(count):
   m,z=sizes(f)
   key=f.read(m)
   content=f.read(z)
   if key==b'0':slots=content
   names+=key
   data+=content
   fields.extend([m,z])
  i+=1
  k.write(f'''
pub fn test_sr_{prefix}_{i}() -> bool:
	facets no_gc, fuel
	var sizes: FixedArray[u32, {len(fields)}]=fixed_new()
	var dst: FixedArray[u8, {n+1}]=fixed_new()
	dst[{n}]=77
''')
  for j,v in enumerate(fields): k.write(f'\tsizes[{j}]={v}\n')
  common=f'input: {literal(data)},names: {literal(names)},sizes: sizes.as_slice()'
  sel=f'partition_lo: 7,partition_hi: 0,selector: {literal(selector)}'
  if mode==3:
   k.write('''	var progress: FixedArray[u32, 2]=fixed_new()
	progress[0]=0
	progress[1]=0
	var replaced=false
	var got: u32=0
	var reads: u32=1
	while reads<4:
		reads+=1
''')
   for branch,previous in [('if replaced',slots),('else',prior)]:
    k.write(f'''		{branch}:
			got=sr_moving({sel},previous: {literal(previous)},{common},attempts: 2,edit progress: progress.as_mut_slice(),edit dst: dst.as_mut_slice())
''')
   k.write(f'''		if got==24: replaced=true
		if got!=24 and got!=23: break
	if reads!={calls}: return false
''')
  else:
   expr='sr_directory('+common if mode==2 else f'sr_native({sel},{common},mode: {mode}'
   k.write(f'\tlet got={expr},edit dst: dst.as_mut_slice())\n')
  k.write(f'\tif got!={code} or dst[{n}]!=77: return false\n')
  if n:
   k.write(f'''	let want: Slice[u8]={literal(answer)}
	for j in 0..<want.len:
		if dst[j]!=want[j]: return false
''')
  k.write('\treturn true\n')
