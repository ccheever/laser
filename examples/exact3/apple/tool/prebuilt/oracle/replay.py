import vectors
from pathlib import Path
from itertools import accumulate

def cases(lit):
    result=[Path('oracle/stages.lsrk').read_text()]
    for i,row in enumerate(vectors.read('rows.tsv').splitlines()):
        op,arg,raw,answer=row.split('\t')
        b=bytes.fromhex(raw)
        expected=bytes.fromhex(answer)
        result.append(f'\npub fn test_{op}_{i}() -> bool:\n\tfacets no_gc, fuel')
        def put(s):
            result.append('\t'+s)
        if op=='warm':
            errors=['warm open compiles','missing install','missing launch','missing first scene']
            lines=expected.decode().splitlines()
            indices=[errors.index(line) for line in lines]
            assert indices==sorted(set(indices))
            put(f'return at_prebuilt_warm({lit(b)})=={sum(1<<j for j in indices)}')
        elif op in ['file','env','inert']:
            put(f'return at_prebuilt_{op}({lit(b)})=={str(bool(expected[0])).lower()}')
        elif op=='files':
            put(f'return at_prebuilt_fixture(data: {lit(b)}, expected: {lit(expected)})')
        elif op=='digest':
            put('var buf: FixedArray[u8,64]=fixed_new()')
            put(f'if not at_prebuilt_digest(data: {lit(b)},edit dst: buf.as_mut_slice()): return false')
            put(f'return buf.as_slice().eq_at(0,{lit(expected)})')
        else:
            if op=='swift':
                words=b.split(b'\0') if int(arg) else []
                assert len(words)==int(arg)
                put(f'var ends: FixedArray[u32,{max(1,len(words))}]=fixed_new()')
                for j,n in enumerate(accumulate(map(len,words))):
                    put(f'ends[{j}]={n}')
                call=f'swift(args: {lit(b"".join(words))},ends: ends.as_slice().take({len(words)})'
            elif op=='links':
                call='links(lists: '+('true' if int(arg) else 'false')
            elif op in ['rust','measure']:
                call=f'rust_flags(kind: {arg},measure: '+('true' if op=='measure' else 'false')
            elif op in ['ordinary','selection']:
                call=f'ordinary(kind: {arg},mode: '+('2' if op=='selection' else '1')
            else:
                call=f'{op}(kind: {arg}'
            n=len(expected)
            put(f'var buf: FixedArray[u8,{n}]=fixed_new()')
            put('buf[0]=1')
            put(f'if at_prebuilt_{call},edit dst: buf.as_mut_slice().take_mut({n-1}))!=-{n} or buf[0]!=1: return false')
            put(f'if at_prebuilt_{call},edit dst: buf.as_mut_slice())!={n}: return false')
            put(f'return buf.as_slice().eq_at(0,{lit(expected)})')
    return '\n'.join(result)+'\n'

def leases(lit):
    paths=[]
    def trace(events,outcome):
        paths.append((events,outcome))
    start=[(0,0),(1,0),(2,0)]
    close=[(18,0),(19,0)]
    drop=[(17,0)]+close
    trace(start+[(6,1)]+close,1)
    trace(start+[(6,0),(7,0),(8,1)]+close,2)
    trace([(0,0),(1,0),(2,1),(3,0),(4,0),(5,0),(2,1),(4,0),(19,0)],2)
    built=start+[(i,0) for i in range(6,17)]
    trace(built+drop,4)
    trace(built[:4]+[(7,1)]+built[6:]+drop,4)
    for i,(op,_) in enumerate(built):
        if i==0: continue
        cleanup=[] if op==1 else [(19,0)] if op==2 else close if op<12 else drop
        trace(built[:i]+[(op,2)]+cleanup,3)
    body=Path('oracle/lease_cases.lsrk').read_text()
    for i,(steps,outcome) in enumerate(paths):
        seq,replies=map(bytes,zip(*steps))
        body+=f'\npub fn test_lease_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn at_prebuilt_trace(sequence: {lit(seq)},replies: {lit(replies)},outcome: {outcome})\n'
    return body

def jobs(lit):
    body=Path('oracle/jobs.lsrk').read_text()
    paths=[]
    def emit(steps,kind=0,hit=0,fail=99,cancel=99,mismatch=99,code=0,pub=False):
        args=f'steps: {lit(bytes(steps))},kind: {kind},hit: {hit},fail_at: {fail},cancel_at: {cancel},mismatch: {mismatch},code: {code},published: {str(pub).lower()}'
        paths.append(f'\npub fn test_prepare_{len(paths)}() -> bool:\n\tfacets no_gc, fuel\n\treturn at_prebuilt_path({args})\n')
    cold=list(range(8))+list(range(9,28))
    emit(cold+[29,31],pub=True)
    emit([s for s in cold if s!=6]+[29,31],kind=1,pub=True)
    emit(list(range(6))+[8,31],hit=1,pub=True)
    emit(list(range(8))+[8,31],hit=2,pub=True)
    emit(list(range(7))+[31],hit=3,code=1)
    for i,s in enumerate(cold[1:],1):
        cleanup=([28] if 13<s<26 else [])+([29] if s>9 else [])+([30] if 7<s<27 else [])+([31] if s>1 else [])
        emit(cold[:i+1]+cleanup,fail=s,code=90)
        if s in [15,25]:
            emit(cold[:i+1]+cleanup,mismatch=s,code=2 if s==15 else 3)
    emit(cold[:cold.index(13)+1]+[28,29,30,31],cancel=13)
    return body+''.join(paths)

def stamp(lit):
    body=''
    full=[0,1,3,4,5]+list(range(6,16))+list(range(17,41))
    ordinary=[0,1,2,3,4,6,7,8,9,16,17,18,20,21,22,23,24,25,27,30,31,32,33,35,36,37,38,39,40]
    examples=[(ordinary,0,0,0,99,0),(full,2,3,1,26,0),([0,1,3],2,0,0,99,1)]
    for op in [4,6,7,8,9,14,17,23,27,35,39,40]:
        examples.append((full[:full.index(op)+1]+([41] if op>8 else []),1,2,1,op,98))
    for i,(steps,prev,kind,opt,fail,expected) in enumerate(examples):
        args=f'steps: {lit(bytes(steps))},previous: {prev},kind: {kind},option: {opt},fail_at: {fail},expected: {expected}'
        body+=f'\npub fn test_stamp_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn at_prebuilt_stamp_case({args})\n'
    return body
