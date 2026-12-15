from pathlib import Path
import struct,re,sys

def unhex(x):
    return b'' if x=='-' else bytes.fromhex(x)

def status(reason):
    if not reason: return 0,0,0
    if reason.startswith("logic ABI: Truncated"):
        x,y=map(int,re.findall('[0-9]+',reason))
        return 1,x,y
    for i,word in [(10,'BadCount'),(11,'BadUtf8'),(16,'UnknownValueTag'),(17,'NonFiniteValue'),(18,'ValueTooDeep')]:
        if reason.startswith('logic ABI: '+word):
            return i,int((re.findall('[0-9]+',reason) or [0])[0]),0
    if reason.startswith('logic ABI: TryFromIntError'):return 56,0,0
    if reason.startswith('logic ABI: '):return 54,0,0
    for row in Path('oracle/errors.tsv').read_text().splitlines():
        code,msg=row.split('\t')
        if reason.startswith(msg):return int(code),0,0
    raise ValueError(reason)

def embed(trace):
    cases=[]
    large=[]
    lines=trace.splitlines()
    for j,row in enumerate(lines,1):
        name,kind,mode,f,b,wire,err=row.split()
        if kind in ('R','A'):continue
        if any(s.startswith('@') for s in [f,b,wire]):
            large.append(row)
            continue
        mode=int(mode)+(100 if kind=='E' else 0)
        f,b,wire=map(unhex,[f,b,wire])
        error,x,y=status(unhex(err).decode())
        assert len(f)%8==0 and len(f)<=16384 and len(wire)<=4096
        words=spans=mask=b''
        if j<len(lines) and lines[j].split()[1]=='A':
            expect=lines[j].split()
            words,spans,mask=map(unhex,expect[3:6])
            assert len(mask)*8==len(words) and not error
        cases.append(struct.pack('<10I',j,mode,len(f)//8,len(b),len(wire),error,x,y,len(mask),len(spans))
                     +f+b+wire+mask+words+spans)
    block=b''
    tests=Path('oracle/replay.lsrk').read_text()
    for i,c in enumerate(cases):
        block+=c
        if len(block)>10000 or i==len(cases)-1:
            body=''.join(f'\\x{x:02x}' for x in block)
            tests+=f'\npub fn test_labi_{i}() -> u32:\n\tfacets no_gc, fuel\n\treturn labi_replay(b"{body}")\n'
            block=b''
    return tests,len(cases),len(large)

if __name__=='__main__':
    print(embed(Path(sys.argv[1]).read_text())[0])
