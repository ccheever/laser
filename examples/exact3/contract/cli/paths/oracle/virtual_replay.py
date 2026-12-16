"""Turn Rust records into replay tests. Script I/O outcomes, compare decisions."""
from pathlib import Path


def literal(s):
    return 'b"'+''.join('\\x%02x'%i for i in s)+'"'


def string(s):
    return literal(bytes.fromhex(s))


def emit(module, i, call):
    tests[module].extend([f'pub fn test_cli_{module}_{i}() -> bool:', '\tfacets no_gc, fuel',
                          '\treturn '+call, ''])


tests = {m:[Path(m+'_test.in').read_text()] for m in ['read','walk']}
for i,line in enumerate(Path('virtual.tsv').read_text().splitlines()):
    module,*data = ['' if x=='-' else x for x in line.split('\t')]
    if module=='read':
        mode,raw,fault,code,body,rel,*ops=data
        trace=bytearray()
        for step in ops:
            op,name,cap=step.split(':')
            name=bytes.fromhex(name)
            status = 0
            if op==fault:
                status=2
            elif name==b'gone':
                status=1
            elif op=='5' and name in (b'dir',b'link'):
                status=4
            trace.extend([int(op),status,int(cap),len(name)])
            trace.extend(name)
        call=f'cli_read_trace(mode: {mode}, raw: {string(raw)}, terminal: {code}, expected: {string(body)}, rel: {string(rel)}, trace: {literal(trace)})'
    else:
        limit,depth,entries,fault,code,count,files,trunc=data
        names={0:[],3:['a.contract','b','z.contract'],9:['dir','gone','link','a.contract','dir.contract','.git','target','node_modules','q.contract']}[int(count)]
        packed=b''.join(bytes([len(s)])+s.encode() for s in sorted(names[:int(entries)]))
        cut=str(len(names)>int(entries)).lower()
        call=f'cli_walk_trace(limit: {limit}, depth: {depth}, entries: {entries}, fault: {fault}, terminal: {code}, root: {literal(packed)}, cut: {cut}, answer: {string(files)}, truncated: {trunc})'
    emit(module,i,call)

# State transitions for private requests, exact charge, invalid UTF-8,
# pinned declarations, unavailable reads and insufficient credit.
for i,(mode,status,phase,active,pinned,path,canon,reply,credit,answer,used) in enumerate([
    (0,0,0,0,0,b'x',b'',b'',0,1,3), (0,0,1,0,0,b'x',b'/w',b'',0,2,3),
    (0,4,2,0,0,b'x',b'/w',b'',0,12,3), (0,0,2,0,0,b'x',b'/w',b'',0,3,3),
    (0,0,3,0,0,b'x',b'/w',b'',0,10,3), (0,0,2,0,0,b'x',b'/w/\xff',b'',0,12,3),
    (3,0,0,1,0,b'/else',b'',b'',4,15,3), (3,0,0,1,0,b'/w/y',b'',b'',4,3,3),
    (3,2,7,1,0,b'/w/y',b'',b'5-byte read limit',5,14,3),
    (3,2,7,1,0,b'/w/y',b'',b'ordinary',5,11,3),
    (3,0,7,1,0,b'/w/y',b'',b'\xffx',5,10,5), (4,0,0,0,0,b'y',b'',b'',5,8,3),
    (4,0,8,0,0,b'y',b'',b'\xff',5,10,3), (5,0,0,1,1,b'/s/y',b'',b'',3,3,3),
    (5,0,0,1,0,b'/s/y',b'',b'',3,12,3), (5,0,0,0,0,b'/s/y',b'',b'',5,3,3),
    (5,0,7,1,0,b'/w/y',b'',b'\xff',5,16,4), (6,0,0,1,0,b'x',b'',b'',4,1,3),
    (6,0,1,1,0,b'x',b'/other',b'',4,13,3), (6,0,8,0,0,b'x',b'',b'\xff',4,16,3),
    (7,0,0,1,0,b'/w/x',b'',b'abc',3,17,6),(7,0,0,1,0,b'/w/x',b'',b'abc',2,13,3),
    (7,0,0,1,0,b'/w/x',b'',b'',0,17,3),(7,0,0,0,0,b'/x',b'',b'a',0,17,3),
    (8,0,3,0,0,b'',b'',b'',0,18,3), (8,0,3,0,0,b'.',b'',b'',0,18,3),
    (8,0,3,0,0,b'..',b'',b'',0,12,3), (8,0,3,0,0,b'\xff',b'',b'',0,-2,3),
    (8,0,3,0,0,b'a/b',b'',b'',0,4,3), (5,0,3,1,0,b'/w/y',b'',b'',0,7,3),
    (6,0,1,1,0,b'x',b'/w/y',b'',0,3,3), (5,0,0,1,0,b'/w/y',b'',b'',7,3,3),
    (5,0,0,0,0,b'/s/y',b'',b'',2,3,3),
    (6,0,0,0,0,b'/x',b'',b'',0,8,3), (6,0,0,0,1,b'/x',b'',b'',0,17,3),
    (6,0,0,1,1,b'/w/x',b'',b'',0,17,3), (6,0,0,1,1,b'/x',b'',b'',0,13,3),
    (6,0,0,1,1,b'/w/x',b'',b'abc',3,17,6), (6,0,0,1,1,b'/w/x',b'',b'abc',2,13,3),
]):
    args=[mode,status,phase,str(bool(active)).lower(),str(bool(pinned)).lower(),literal(path),literal(canon),literal(reply),credit,answer,used]
    keys='mode status phase active pinned raw canon reply remaining answer used'.split()
    assert len(args)==len(keys)
    emit('read','charge_'+str(i),'cli_charge('+', '.join(k+': '+str(v) for k,v in zip(keys,args))+')')

for module,out in tests.items():
    Path(module+'_test.lsrk').write_text('\n'.join(out)+'\n')
