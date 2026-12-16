"""Replay typed stock constructor events and command completion schedules."""
import struct
from replay import lit

def replay(oracle):
    data=(oracle/'projection.bin').read_bytes()
    cursor=0
    def number():
        nonlocal cursor
        cursor+=4
        return struct.unpack_from('<I',data,cursor-4)[0]
    def part():
        nonlocal cursor
        n=number()
        cursor+=n
        return lit(data[cursor-n:cursor])
    out=['''fn xp_project(kind: u32,g,want: Slice[u8]) -> bool:
	facets fuel
	var tmp: FixedArray[u8,4096]=fixed_new()
	var b: FixedArray[u8,4096]=fixed_new()
	var t: FixedArray[u32,4096]=fixed_new()
	var seen: FixedArray[u32,128]=fixed_new()
	var dst: FixedArray[u8,2048]=fixed_new()
	var n: i64=0
	if kind==0:
		n=xcli_receipt_input(g:,edit tmp: tmp.as_mut_slice(),edit b: b.as_mut_slice(),edit t: t.as_mut_slice(),edit order: seen.as_mut_slice(),edit dst: dst.as_mut_slice().take_mut(want.len))
	else:
		n=xcli_finish(g:,strict: kind==2,edit tmp: tmp.as_mut_slice(),edit b: b.as_mut_slice(),edit t: t.as_mut_slice(),edit seen: seen.as_mut_slice(),edit dst: dst.as_mut_slice().take_mut(want.len))
	return n==as_i64(want.len) and dst.as_slice().eq_at(0,want)

fn xp_trace(mode,failure: u32,want: Slice[u8]) -> bool:
	var s: FixedArray[u32,2]=fixed_new()
	var req: u32=0
	var reply: u32=0
	for i in 0..<want.len:
		req=xcli_invoke(mode:,request: req,reply:,edit s: s.as_mut_slice())
		if req!=as_u32(want[i]): return false
		reply=1
		if req==failure: reply=2
	return xcli_invoke(mode:,request: req,reply:,edit s: s.as_mut_slice())==0''']
    while cursor<len(data):
        out.append(f'''pub fn test_xcli_projection_{len(out)-1}() -> bool:
	facets fuel
	return xp_project(kind: {number()},g: {part()},want: {part()})''')
    assert len(out)==18 and cursor==len(data)
    for i,(mode,fail,steps) in enumerate([
        (0,0,[1,2,4,5,6,7,8,10,11,12]),
        (0,2,[1,2,3,4,5,6,7,8,10,11,12]),
        (0,4,[1,2,4,9,11,12]),
        (0,6,[1,2,4,5,6,9,11,12]),
        (1,0,[4,5,6,7,8,10,12]),
        (1,4,[4,9,12]),
        (1,6,[4,5,6,9,12]),
        (2,0,[5,6,7,8,10,12]),
        (2,6,[5,6,9,12]),
        (3,0,[13,11,14])
    ]):
        out.append(f'''pub fn test_xcli_trace_{i}() -> bool:
	return xp_trace(mode: {mode},failure: {fail},want: {lit(bytes(steps))})''')
    return '\n'.join(out)+'\n'

def mutations(run,body,tests):
    from batch import refuse
    seeds=[
        ('strict lookup','b"strict"','b"strIct"','projection_0'),
        ('integer bits','x: st[6]','x: 0','projection_0'),
        ('argument value','x: tag)','x: tag+1)','projection_0'),
        ('verdict strict','roots:,strict:)','roots:,strict: false)','projection_7'),
        ('exit','op_exit(rank:)','op_exit(rank: 0)','projection_7'),
        ('count','i: 8,x: count','i: 8,x: 0','projection_8'),
        ('applicability','a: level))','a: level)+1)','projection_8'),
        ('skip hook','s[1]=1\n','s[1]=2\n','trace_0'),
        ('cwd fallback','request==2: s[1]=3','request==2: s[1]=4','trace_1'),
        ('encoding refusal','request==4 or request==6','request==6','trace_2'),
        ('parse refusal','request==4 or request==6','request==4','trace_3'),
        ('feedback','request==8: s[1]=10','request==8: s[1]=12','trace_7'),
        ('panic exit','mode==3: s[1]=14','mode==3: s[1]=12','trace_9'),
    ]
    return refuse(run,body,tests,['finish','invoke'],seeds,6,'process')
