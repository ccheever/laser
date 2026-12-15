from pathlib import Path
import struct,os,collections,sys
scratch=Path(os.environ['TMPDIR'])
groups=collections.defaultdict(list)
records=collections.Counter()
with (scratch/'vectors.bin').open('rb') as f:
 while h:=f.read(56):
    op,arg,s,t,e,b,w=struct.unpack('<7Q',h)
    data=f.read(s)
    rest=f.read(t*8+b+w*8)
    assert len(rest)==t*8+b+w*8
    if not op:
        case=data.decode()
        continue
    label='numeric' if op==35 else 'large' if op==34 else 'bound' if op==33 else 'sir' if op==32 else 'names' if op in (29,30) else 'decimal' if op==31 else 'deep' if op==28 else 'style' if op in (25,26) else 'graph' if op==27 else 'codec' if op<=2 else 'format' if op<=4 else 'event' if op<=7 else 'style' if op<=11 else 'stream' if op<=16 else 'graph' if op<=20 else 'math'
    records[case]+=1
    if op==34:
        assert data==rest[:b] and data.endswith(bytes(65537)) and len(data)==65558
        arg=s
        data=data[:-65537]
        s=len(data)
        rest=rest[b:]
        b=0
    if op==28:
        # Compact only the identical Unary(Neg) pairs at field 10.
        assert rest[10*8:10010*8]==struct.pack('<QQ',4,0)*5000
        rest=rest[:10*8]+rest[10010*8:]
        t-=10000
    if op==14 and len(data)==1048576 and not any(data):
        data=b''
        arg=s
        s=0
    groups[label].append(struct.pack('<IQ5I',op,arg,s,t,e,b,w)+data+rest)
print(records,{k:len(v) for k,v in groups.items()})
import gzip
compressed=gzip.compress((scratch/'vectors.bin').read_bytes(),mtime=0)
pin=Path(__file__).with_name('vectors.gz')
if '--record' in sys.argv:pin.write_bytes(compressed)
assert gzip.decompress(pin.read_bytes())==(scratch/'vectors.bin').read_bytes()
for name,rows in groups.items():
 (scratch/(name+'.bin')).write_bytes(b''.join(rows))
(scratch/'counts.json').write_text(__import__('json').dumps(dict(cases=records,groups={k:len(v) for k,v in groups.items()})))
with (scratch/'replay.lsrk').open('w') as f:
 for name,rows in groups.items():
    batch=40
    func='rows'
    if name in ['math','deep','names','decimal','format','style','event','sir','large','bound','numeric']:func=name
    if name in ['stream','graph']:batch=len(rows);func=name
    for i in range(0,len(rows),batch):
        part=rows[i:i+batch]
        enc=''.join(f'\\x{x:02x}' for x in b''.join(part))
        print(f'pub fn test_sw_{name}_{i}() -> bool:\n\treturn sw_replay_{func}(data: b"{enc}", count: {len(part)})',file=f)
generated=(scratch/'replay.lsrk').read_bytes()
committed=Path(__file__).with_name("committed.lsrk")
if '--record' in sys.argv:committed.write_bytes(generated)
assert generated==committed.read_bytes(),"Regenerated K diverged from committed vectors"
