import hashlib,struct

def frames(work):
    with open(work/'vectors.bin','rb') as f:
        for i,name in enumerate((work/'names').read_text().splitlines()):
            n=struct.unpack('<I',f.read(4))[0]
            data=f.read(n)
            assert len(data)==n
            yield i,name,data,struct.unpack_from('<6I8Q',data)
        assert not f.read(1)

def select(work):
    chosen=[]
    seen=set()
    lines=[]
    for i,name,data,h in frames(work):
        op,flags,n,k,d,status,_,_,_,left,steps,visits,events,_=h
        sha=hashlib.sha256(data).hexdigest()
        lines.append(f'{i} {op} {name} {status} {left} {steps} {visits} {events} {sha}\n')
        if sha in seen or n>1024 or k>2048 or len(data)>16500 or steps>5000: continue
        if op>=2 and d>1024: continue
        seen.add(sha)
        chosen.append((i,data))
    return chosen,''.join(lines)

def tests(chosen,literal):
    test=''
    for i,data in chosen:
        test+=f'\npub fn test_dash_{i}() -> u32:\n\tfacets no_gc, fuel\n\treturn dash_small({literal(data)})\n'
    return test
