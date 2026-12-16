"""Build a private effect log for each filesystem fixture, in reverse name order."""
from struct import pack
def frame(s):
    return pack('<I',len(s))+s
def trace(case,swift):
    app=b'/app'
    base=app+b'/modules/apple'
    log=bytearray(frame(app if swift else base)+frame(base))
    seq=0
    def step(flag,result):
        nonlocal seq
        log.extend(pack('<8Q',1,seq,12 if flag==4 else 4,0xffffffff,0,0,len(log)+64,len(result)))
        log.extend(frame(result))
        seq+=1
    if not swift:step(3,b'\0')
    step(0,bytes([int(case>0)]))
    if not case:return log,seq
    if swift:
        step(1,app)
        step(2,base)
        step(6,b'\1')
    tree={b'':[b'Z.swift',b'a.b.swift',b'.hidden.swift',b'a.txt',b'Frameworks',b'apple',b'a'],
          b'apple':[b'launch'],b'a':[b'Map.swift',b'Frameworks'],b'a/Frameworks':[b'Detail.swift']}
    if case>=3:tree[b''].insert(0,b'alias')
    def listing(folder):
        paths=[(folder+b'/'+name).lstrip(b'/') for name in tree[folder]] if case>1 else []
        step(4,b''.join(frame(base+b'/'+p) for p in paths))
        for p in paths:
            if p.startswith(b'.'):continue
            if p==b'alias':
                if swift: step(5,[base,base+b'/Z.swift',app][case-3])
                if case!=5 or not swift:step(3,b'\1')
                return
            if swift:step(5,base+b'/'+p)
            step(3,b'\0')
            if swift and p!=b'apple/launch':
                step(6,bytes([1 if p in tree or p==b'Frameworks' else 2]))
                if p in tree:listing(p)
    listing(b'')
    return log,seq

def directory_test(i,data,want,literal):
    case,swift=data
    log,seq=trace(case,swift)
    fn='at_discover_swift_sources' if swift else 'at_packages_entries'
    return (live_refusals(literal) if swift and case==0 else "")+f"""pub fn test_at_{i}() -> bool:
	facets fuel
	var r: FixedArray[u64,8]=fixed_new()
	var b: FixedArray[u8,{len(want)}]=fixed_new()
	let n={fn}(generation: 1, s: {literal(log)}, edit req: r.as_mut_slice(), edit dst: b.as_mut_slice())
	if n!={len(want)-1} or r[1]!={seq} or r[2]!=0 or (r[7]!=0)!={str(bool(want[0])).lower()}: return false
	return b.as_slice().eq_at(0,{literal(want[1:])})
"""

def live_refusals(literal):
    """Feed individual completions from the Rust discovery oracle into the live driver."""
    from pathlib import Path
    cases=[bytes.fromhex(line.split('\t')[2])[2:] for line in Path('oracle/ownership.tsv').read_text().splitlines() if line.startswith('walk\t')]
    app=b'/app'
    root=app+b'/modules/apple'
    alias=root+b'/alias'
    # Recorded error, request, answer, error kind, base, path, canonical path, detail.
    rows=[
        (1,2,0,1,b'',app,root,b'denied'),
        (2,3,0,1,app,app,root,b'denied'),
        (3,7,0,1,root,alias,root,b'denied'),
        (4,3,0,0,app,app,app,b''),
        (5,3,0,0,app,app,b'/application',b''),
        (6,7,0,0,root,alias,b'/application',b''),
        (7,11,1,0,root,alias,root,b''),
        (8,10,1,0,root,alias,root,b''),
        (9,11,0,0,root,alias,alias,b''),
        (10,4,0,0,root,root,root,b''),
        (11,5,0,1,root,root,root,b'read'),
        (12,5,0,2,root,root,root,b'entry'),
    ]
    lines=['pub fn test_at_live_refusals() -> bool:', '\tfacets fuel',
           '\tvar req: FixedArray[u64,9]=fixed_new()', '\tvar dst: FixedArray[u8,128]=fixed_new()', '\treq[0]=9']
    for seq,(i,op,value,error,*parts) in enumerate(rows):
        answer=cases[i]
        assert answer
        body=literal(b''.join(map(frame,parts)))
        n=len(answer)
        lines.extend([f'\treq[2]={op}',f'\treq[3]={value}',f'\treq[5]={error}',f'\treq[8]={seq}'])
        call=f'at_discover_swift_sources(generation: 9, s: {body}, edit req: req.as_mut_slice(), edit dst: dst.as_mut_slice()'
        lines.append(f'\tif {call}.take_mut({n-1}))!=-{n} or req[1]!={seq}: return false')
        lines.append(f'\tif {call}.take_mut({n}))!={n} or req[2]!=0 or req[7]==0 or not dst.as_slice().eq_at(0,{literal(answer)}): return false')
    return '\n'.join(lines)+'\n\treturn true\n'
