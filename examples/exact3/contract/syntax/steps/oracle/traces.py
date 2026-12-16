from pathlib import Path
import struct,zlib,sys
def calls(path="calls.bin"):
    data=Path(path).read_bytes()
    i=0
    while i<len(data):
        start=i
        header=struct.unpack_from('<6I',data,i)
        i+=24
        parts=[]
        for _ in range(13):
            n,=struct.unpack_from('<I',data,i)
            i+=4
            parts.append(data[i:i+n])
            i+=n
        yield header,parts,data[start:i]
    assert i==len(data)
def unique(path="calls.bin"):
    seen=set()
    for header,parts,data in calls(path):
        if data not in seen:
            seen.add(data)
            yield header,parts,data
def lit(data):
    return 'b"'+''.join(chr(x) if 32<=x<=126 and x not in [34,92] else f'\\x{x:02x}' for x in data)+'"'
if __name__=='__main__':
    records=list(unique())
    print(len(records),'unique calls', 'max token words',max(len(p[0])//4 for h,p,d in records),file=sys.stderr)
    suite='extra' if sys.argv[1:]==['extra'] else 'call'
    for i,(h,p,d) in enumerate(records):
        assert len(p[0])<=24000 and len(p[10])<=66000
        print(f'pub fn test_cs_steps_{suite}_{i}() -> bool:')
        print('  return cs_st_replay('+lit(d)+')')
