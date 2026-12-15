import pathlib,os,sys,struct,subprocess
s=pathlib.Path(os.environ['S'])
def vectors():
 with open(s/'disk.bin','rb') as f:
  while h:=f.read(4):
   a=f.read(struct.unpack('<I',h)[0])
   b=f.read(struct.unpack('<I',f.read(4))[0])
   yield a,b
def literal(data):return 'b"'+''.join('\\x%02x'%b for b in data)+'"'
def write(path,items):
 with path.open('w') as f:
  f.write((s/'faults.lsrk').read_text())
  for i,(a,b) in items:
   f.write(f'''
pub fn test_sf_disk_{i}() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u8, {len(b)+1}]=fixed_new()
	dst[{len(b)}]=222
	let want: Slice[u8]={literal(b)}
	let n=sf_session(input: {literal(a)},edit output: dst.as_mut_slice())
	if n!=want.len or dst[{len(b)}]!=222: return false
	for i in 0..<want.len:
		if want[i]!=dst[i]: return false
	return true
''')
if __name__=='__main__':
 batch=[];count=0;n=0;seen=set()
 for i,(a,b) in enumerate(vectors()):
  if (a,b) in seen:continue
  seen.add((a,b))
  if len(b)>1048575:continue
  batch.append((i,(a,b)))
  n+=len(a)+len(b)
  if n>=800000 or len(batch)>75:
   path=s/'diskv.lsrk'
   write(path,batch)
   subprocess.run([os.environ['LASER'],'test',path],check=True)
   count+=len(batch);batch=[];n=0
 if batch:
  write(s/'diskv.lsrk',batch)
  subprocess.run([os.environ['LASER'],'test',s/'diskv.lsrk'],check=True)
  count+=len(batch)
 print('Pilot unique',count,'of',len(seen))
