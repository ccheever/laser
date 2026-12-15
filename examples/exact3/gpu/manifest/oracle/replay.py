from vectors import *
def literal(data):
    return 'b"'+''.join('\\x%02x'%b for b in data)+'"'

v=list(vectors())

assert set(x[0] for x in v)==set(range(34))
test=(S/'gm.lsrk').read_text()+'\n'+Path('tests.lsrk').read_text()+"\n"+Path("boundaries.lsrk").read_text()
buf=bytearray()
start=0
def flush():
    global buf,start,test
    if buf:
        test+=f'\npub fn test_gm_vec_{start}() -> u32:\n\tfacets no_gc, fuel\n\treturn gm_replay({literal(buf)})\n'
    buf=bytearray()
    start=i
for i,(op,cfg,s,flag,b,name) in enumerate(v):
    if len(s)==1000000:
        assert s==b'a'*1000000 and op==3 and flag==0
        (S/'long.lsrk').write_text(f'''
pub fn gm_million() -> bool:
	facets no_gc, fuel
	var million: FixedArray[u8, 1000000]=fixed_new()
	for i in 0..<1000000:
		million[i]=97
	var dst: FixedArray[u8, 32]=fixed_new()
	let n=gm_sha256(s: million.as_slice(), edit dst: dst.as_mut_slice())
	return n==32 and gm_eq(s: dst.as_slice(), p: 0, text: {literal(b)})
''')
        continue
    assert len(b)<=4096
    if len(buf)+len(s)+len(b)>5400 or i-start>=24:flush()
    buf.extend(struct.pack('<5I',op,cfg,len(s),flag,len(b))+s+b)
flush()
(S/'replay.lsrk').write_text(test)
(S/'tests.lsrk').write_text((S/'gm.lsrk').read_text()+(S/'long.lsrk').read_text())
trace=(S/'checkpoints').read_bytes()
assert len(trace)==(len(range(0,1000000,8192))+1)*32
long=next(x for x in v if len(x[2])==1000000)
assert trace[-32:]==long[4]
with (S/'replay.lsrk').open('a') as out:
    for j,start in enumerate(range(0,1000000,8192)):
        initial=trace[j*32:j*32+32]
        want=trace[j*32+32:j*32+64]
        n=min(8192,1000000-start)
        out.write(f'\npub fn test_gm_sha_{j}() -> bool:\n\tfacets no_gc, fuel\n\treturn gm_checkpoint(start: {start}, n: {n}, initial: {literal(initial)}, expected: {literal(want)})\n')
