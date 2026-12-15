import struct,pathlib,os,sys
s=pathlib.Path(os.environ['S'])
src=s/sys.argv[1]
def literal(b):return 'b"'+''.join('\\x%02x'%c for c in b)+'"'
with open(src/'chain.bin','rb') as f, open(s/'chain.lsrk','w') as k:
 k.write((s/'full.lsrk').read_text())
 i=0
 while h:=f.read(9):
  tag,n,m=struct.unpack('<BII',h)
  b=f.read(n)
  a=struct.unpack('<%dQ'%m,f.read(8*m))
  if tag==0:sel=b;continue
  i+=1
  k.write(f'\npub fn test_sr_native_{i}() -> bool:\n\tfacets no_gc, fuel\n')
  if tag==2:
   k.write(f"""	var dst: FixedArray[u8, 64]=fixed_new()
	var sizes: FixedArray[u32, 2]=fixed_new()
	sizes[0]=1
	sizes[1]={len(b)}
	return sr_native(partition_lo: 7,partition_hi: 0,selector: {literal(sel)},input: {literal(b)},names: b"0",sizes: sizes.as_slice(),mode: 0,edit dst: dst.as_mut_slice())=={a[0]}
""")
  elif tag==1:
   k.write(f'\tvar dst: FixedArray[u64, 16]=fixed_new()\n\tlet ok=sr_native_head(selector: {literal(sel)},slots: {literal(b)},edit dst: dst.as_mut_slice())\n')
   for j,v in enumerate(a):k.write(f'\tif dst[{j}]!={v}: return false\n')
   k.write('\treturn '+('ok' if m else 'not ok')+'\n')
  else:
   frm=4096
   if tag==5:
    frm,a=a[0],a[1:]
    m-=1
   k.write(f'''	var dst: FixedArray[u64, 3]=fixed_new()
	var first: FixedArray[u8, {max(1,m)}]=fixed_new()
	let status=sr_native_log_end(lo: 0x0707070707070707,hi: 0x0707070707070707,file: 9,from: {frm},input: {literal(b)},edit result: dst.as_mut_slice(),edit first: first.as_mut_slice())
''')
   if tag in (3,5):
    k.write(f'\treturn status=={a[0]}'+(f' and dst[0]=={a[1]} and dst[1]=={a[2]}' if m==3 else '')+'\n')
   else:
    k.write(f'''	let want: Slice[u8]={literal(bytes(a))}
	if status!=0 or dst[2]!=as_u64(want.len): return false
	for j in 0..<want.len:
		if first[j]!=want[j]: return false
	return true
''')
