"""Generate K comparisons from Rust application observations."""
from pathlib import Path
import struct


def lit(s):
    if isinstance(s,str):
        s=s.encode()
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else '\\x%02x'%x for x in s)+'"'


def packed(s):
    return lit(b''.join(struct.pack('<I',int(x)) for x in s.split(',') if x))


def strings(s):
    if s=="-":
        return lit(b"")
    data=b''
    for pair in filter(None,s.split(',')):
        n,raw=pair.split(':')
        assert len(raw)==int(n)*2
        data+=bytes([int(n)])+bytes.fromhex(raw)
    return lit(data)


def truth(x):
    return ['false','true'][int(x)]


def handles(data,words):
    pairs=[]
    for word in words:
        pairs.extend([len(data),len(word)])
        data+=word
    return data,packed(','.join(map(str,pairs)))


unpack='''
fn cli_unpack(data: Slice[u8], edit rows: Slice[u32]) -> u32:
	let n=data.len/4
	for j in 0..<n:
		let p=j*4
		rows[j]=as_u32(data[p])|(as_u32(data[p+1])<<8)|(as_u32(data[p+2])<<16)|(as_u32(data[p+3])<<24)
	return n
'''
pairs='''
fn cli_result_pairs(data: Slice[u8], spans: Slice[u32], buf: Slice[u8]) -> bool:
	var p: u32=0
	let n=spans.len/2
	for j in 0..<n:
		if p>=data.len: return false
		let len=as_u32(data[p])
		if spans[j*2+1]!=spans[j*2]+len or not buf.eq_at(spans[j*2],data.tail(p+1).take(len)): return false
		p+=1+len
	return p==data.len
'''
tests={}
for name in ['metadata','kept','uses','warnings','files','schedule','publish_warnings']:
    src=Path(name+'_test.in').read_text()
    i=src.index('\n')
    tests[name]=[src[:i]+'\n'+(pairs if name in ['kept','metadata'] else unpack)+src[i:]]


def test(name,call):
    tests[name].append(f'''pub fn test_cli_{name}_{len(tests[name])}() -> bool:
	facets no_gc, fuel
	return {call}
''')


for row in Path('apps.tsv').read_text().splitlines():
    kind,*parts=row.split('\t')
    if kind=='json':
        src,dep,lines=parts
        test('metadata',f'cli_metadata_case(s: {lit(bytes.fromhex(src))}, dep: {dep}, data: {strings(lines)})')
    elif kind=='import':
        src,value=parts
        test('metadata',f'cli_child_import({lit(bytes.fromhex(src))})=={value}')
    elif kind=='kept':
        ts,src,values=parts
        test('kept',f'cli_kept_case(s: {lit(bytes.fromhex(src))}, ts: {truth(ts)}, mode: 0, data: {strings(values)})')
    elif kind=='files':
        names,order=parts
        data,paths=handles('',names.split(',') if names else [])
        ids=bytes(int(w) for w in order.split(',') if w)
        test('files',f'cli_sort_case(data: {lit(data)}, paths: {paths}, want: {lit(ids)})')
    elif kind=='use':
        data,rs,ss,name,command,want=parts
        test('uses',f'cli_use_case(data: {lit(bytes.fromhex(data))}, rs: {packed(rs)}, ss: {packed(ss)}, name: {lit(name)}, commands: {truth(command)}, want: {want})')
    elif kind=='uses':
        data,*tables=parts
        body=', '.join(f'{name}: {packed(table)}' for name,table in zip(['rs','ss','types','fs','ms','ls','want'],tables))
        test('uses',f'cli_uses_case(data: {lit(bytes.fromhex(data))}, {body})')
    elif kind=='schedule':
        present,base,data,names,state,uses,want=parts
        test('schedule',f'cli_schedule_case(present: {truth(present)}, base: {lit(bytes.fromhex(base))}, data: {lit(bytes.fromhex(data))}, names: {packed(names)}, state: {packed(state)}, uses: {packed(uses)}, want: {packed(want)})')
    elif kind=='warning':
        code,call,lines,text,key,ts,msg=parts
        data,parts=handles('',lines.split(',') if lines else [])
        data,table=handles(data,[key] if key else [])
        test('warnings',f'cli_warn_case(kind: {code}, call: {lit(call)}, data: {lit(data)}, parts: {parts}, table: {table}, text: {lit(bytes.fromhex(text))}, ts: {truth(ts)}, message: {lit(bytes.fromhex(msg))})')
        test('publish_warnings',f'cli_publish_case(kind: {code}, data: {lit(data+call)}, call_at: {len(data)}, parts: {parts}, table: {table}, text: {lit(bytes.fromhex(text))}, ts: {truth(ts)}, message: {lit(bytes.fromhex(msg))})')
    else:
        raise AssertionError(kind)

# Protocol checks include EOF, skipped entries and unreadable directories.
for phase,status,want in [(0,0,5),(1,0,2),(1,1,3),(2,0,0),(2,1,4),(5,0,0),(5,1,6),
    (6,0,7),(7,0,0),(7,1,8),(8,0,9),(9,2,9),(9,0,13),(9,1,10),(11,0,9),(12,0,9),
    (13,0,14),(14,0,15),(14,8589934593,15),(15,0,0),(15,1,16),(16,0,17),(16,1,17),(99,0,-2)]:
    test('files',f'cli_io_case(phase: {phase}, depth: 0, status: {status}, name: b"app.ts", kept: false, expected: {want})')
test('files','cli_io_case(phase: 0, depth: 0, status: 0, name: b"", kept: true, expected: 1)')
test('files','cli_io_case(phase: 9, depth: 1, status: 0, name: b"", kept: false, expected: 12)')
test('files','cli_io_case(phase: 9, depth: 1, status: 1, name: b".foo", kept: false, expected: 9)')
for label in ['target','dist','assets','node_modules','strings','normal','nested']:
    for depth in (5,6):
        want=8 if label in ['normal','nested'] and depth<6 else 9
        test('files',f'cli_io_case(phase: 10, depth: {depth}, status: 1, name: {lit(label)}, kept: false, expected: {want})')
for label in ['.ts','.d.ts','.rs','a.ts','a.rs','a.d.ts','x','t.d.rs','ts','js','x.TS','app.tsx','data.ts']:
    want=11 if label.endswith(('.rs','.ts')) and not label.endswith('.d.ts') else 9
    test('files',f'cli_io_case(phase: 10, depth: 0, status: 0, name: {lit(label)}, kept: false, expected: {want})')
for name,body in tests.items():
    Path(name+'_test.lsrk').write_text('\n'.join(body))
