import pathlib,struct,os,sys,hashlib
s=pathlib.Path(os.environ['S'])
def cases():
 with open(s/'harvest/reader.bin','rb') as f:
  while h:=f.read(16):
   d,n,c,m=struct.unpack('<4I',h)
   yield struct.unpack('<%dI'%d,f.read(4*d)),f.read(n),c,f.read(m)
def blob(b):
 return 'b"'+''.join('\\x%02x'%x for x in b)+'"'
def emit(path,items):
 with open(path,'w') as f:
  f.write((s/'reader.lsrk').read_text())
  for i,(d,b,c,m) in enumerate(items):
   f.write(f'\npub fn test_sr_case_{i}() -> bool:\n\tfacets no_gc, fuel\n')
   f.write(f'\tvar dst: FixedArray[u8, {len(m)+1}]=fixed_new()\n')
   f.write(f'\tvar ids: FixedArray[u32, {max(1,len(d))}]=fixed_new()\n')
   for j,v in enumerate(d): f.write(f'\tids[{j}]={v}\n')
   f.write(f'\tdst[{len(m)}]=95\n')
   f.write(f'\tlet got=sr_read(input: {blob(b)}, directory: ids.as_slice().take({len(d)}), edit dst: dst.as_mut_slice())\n')
   f.write(f'\tif got!={c} or dst[{len(m)}]!=95: return false\n')
   if m:
    f.write(f'\tlet expected: Slice[u8]={blob(m)}\n\tfor j in 0..<expected.len:\n\t\tif dst[j]!=expected[j]: return false\n')
   f.write('\treturn true\n')
small={}
total=0
for d,b,c,m in cases():
 total+=1
 key=(c, bool(m and m[32:36]!=bytes(4)))
 if not key in small or len(small[key][1])>len(b):
  small[key]=(d,b,c,m)
print(total,'numbered vectors',[(k,len(b)) for k,(_,b,_,_) in small.items()])
for d,b,c,m in cases():
 if c==12 and any(i<2 and n==184 and b[sum(d[1:j:2])+36] in range(1,7) for j,(i,n) in enumerate(zip(d[::2],d[1::2])) for j in [j*2]):
  small["run missing"]=(d,b,c,m)
  break
emit(s/'replay.lsrk',list(small.values()))
# Pilot starts a fresh fuel budget per zero argument test.
if '--bulk' in sys.argv:
 import subprocess
 group=[]
 seen=set()
 total=passed=length=0
 def run(batch):
  path=s/'bulk.lsrk'
  emit(path,batch)
  subprocess.run([os.environ['LASER'],'test',path],check=True)
 for d,b,c,m in cases():
  h=(d,hashlib.sha256(b).digest(),c,hashlib.sha256(m).digest())
  if h in seen:continue
  seen.add(h)
  size=len(b)+len(m)
  if size>131072:continue
  group.append((d,b,c,m))
  length+=size
  if length>=4200000 or len(group)>=480:
   run(group)
   passed+=len(group)
   group=[]
   length=0
 if group:
  run(group)
  passed+=len(group)
 print('Pilot unique',passed,'of',len(seen))
