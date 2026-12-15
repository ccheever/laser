import pathlib,os,sys,struct,json
S=pathlib.Path(os.environ['S'])
v=S/'ref/vectors'
def literal(s):
 return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else '\\x%02x'%c for c in s)+'"'
counts={}
dest=S/'replay.lsrk'
with dest.open('w') as f:
 f.write((S/'ce.lsrk').read_text()+pathlib.Path('oracle/wire.lsrk').read_text()+pathlib.Path('oracle/replay.lsrk').read_text())
 for pattern in sys.argv[1:]:
  files=sorted(v.glob(pattern+'.bin'))
  assert files
  for path in files:
   data=path.with_suffix('.data')
   extra=literal(data.read_bytes()) if data.exists() else 'b""'
   rows=path.read_bytes()
   p=0
   group=path.stem
   name=group.replace('-','_')
   count=0
   while p<len(rows):
    start=p
    idx=count
    while p<len(rows) and p-start<24000 and count-idx<128:
     p+=44+sum(struct.unpack_from('<IIII',rows,p+28))
     count+=1
    size=8192 if group=="link" else 32768 if group=="record" and idx==0 else 2048
    f.write(f'\npub fn test_ce_vec_{name}_{idx}() -> u32:\n\tvar dst: FixedArray[u8, {size}]=fixed_new()\n\treturn ce_replay(rows: {literal(rows[start:p])}, data: {extra}, edit dst: dst.as_mut_slice())\n')
   assert p==len(rows)
   counts[group]=count
print(counts)
(S/'counts.json').write_text(json.dumps(counts))
