from replay import lit
import shutil,struct,os

def compare(run,oracle,w):
    os.environ.pop('EXACT3_FEEDBACK_SESSION',None)
    os.environ['EXACT3_FEEDBACK_CONFIG_DIR']=str(w/'cfg')
    os.environ['EXACT3_FEEDBACK_AUTO_SEND']='0'
    for src in [oracle/'outputs.rs',oracle/'adapter/publish.rs','process/oracle/adapter/loan.rs']:
        shutil.copy(src,w)
    run.link(w/'outputs.rs','outputs','-L','.','-lstatic=manual')
    count=int(run.run(w/'outputs'))
    assert count==96 and (w/'web-output.bin').read_bytes()==(oracle/'web-output.bin').read_bytes()
    return count

def replay(oracle):
    data=(oracle/'web-output.bin').read_bytes()
    cursor=0
    def field():
        nonlocal cursor
        n,=struct.unpack_from('<I',data,cursor)
        cursor+=4+n
        return lit(data[cursor-n:cursor])
    out=['''fn xl_print(g,extra,want: Slice[u8],json: bool) -> bool:
	facets fuel
	var t: FixedArray[u64,32768]=fixed_new()
	var b: FixedArray[u8,131072]=fixed_new()
	var stack: FixedArray[u32,192]=fixed_new()
	var tmp: FixedArray[u8,4096]=fixed_new()
	var dst: FixedArray[u8,8192]=fixed_new()
	if want.len>8192: return false
	let n=xcli_web_print(json:,g:,extra:,edit t: t.as_mut_slice(),edit b: b.as_mut_slice(),edit stack: stack.as_mut_slice(),edit tmp: tmp.as_mut_slice(),edit dst: dst.as_mut_slice().take_mut(want.len))
	return n==as_i64(want.len) and dst.as_slice().eq_at(0,want)

fn xl_build(kind,problem: u32,json,closure: bool,trace: Slice[u8],code: u32) -> bool:
	facets fuel
	var s: FixedArray[u32,3]=fixed_new()
	var options: FixedArray[u32,15]=fixed_new()
	var dst: FixedArray[u8,128]=fixed_new()
	if kind!=0: options[0]=1
	if kind==3: options[11]=1
	if kind==4: options[10]=1
	if kind==5: options[7]=1
	if json: options[13]=1
	if closure: options[14]=1
	var op: u32=0
	var reply: u32=0
	for i in 0..<trace.len:
		op=xcli_web_step(options: options.as_slice(),op:,reply:,code: 2,error: b"err",edit s: s.as_mut_slice(),edit dst: dst.as_mut_slice())
		if op!=as_u32(trace[i]): return false
		if op==7 and (s[2]!=7 or not dst.as_slice().eq_at(0,b"closure")): return false
		if op==10 and not dst.as_slice().eq_at(0,b"Cannot write the build result: err\\n"): return false
		reply=1
		if op==problem: reply=2
	return s[1]==code
''']
    for i in range(4):
        g,extra=field(),field()
        for json in ('false','true'):
            out.append(f'''pub fn test_xcli_publish_{len(out)-1}() -> bool:
	facets fuel
	return xl_print(g: {g},extra: {extra},want: {field()},json: {json})''')
    assert cursor==len(data)
    for i,(kind,failure,json,closure,trace,code) in enumerate([
        (0,0,0,0,[2,7,8,9,11],2),(6,1,1,1,[1,2,8,9,11],2),
        (3,0,0,1,[1,3,8,9,11],2),(4,0,1,0,[1,4,7,8,9,11],2),
        (5,0,0,0,[1,5,7,8,9,11],2),(5,0,1,0,[1,6,7,8,9,11],2),
        (6,9,0,0,[1,6,7,8,9,10,11],3)
    ]):
        out.append(f'''pub fn test_xcli_build_{i}() -> bool:
	facets fuel
	return xl_build(kind: {kind},problem: {failure},json: {str(bool(json)).lower()},closure: {str(bool(closure)).lower()},trace: {lit(bytes(trace))},code: {code})''')
    return '\n'.join(out)+'\n'

def mutations(run,body,tests):
    from batch import refuse
    return refuse(run,body,tests,['publish'],[
        ('invalid input','options[0]!=0','options[0]==0','build_0'),
        ('revision','reply==2: s[0]=2','reply==1: s[0]=2','build_1'),
        ('embedded','options[11]!=0','options[11]==0','build_2'),
        ('measurement','options[13]==0','options[13]!=0','build_5'),
        ('closure','b"closure"','b"Closure"','build_0'),
        ('output exit','s[1]=3','s[1]=2','build_6'),
        ('verdict prefix','b": "','b"- "','publish_0'),
        ('compact newline','dst[as_u32(n)]=10','dst[as_u32(n)]=32','publish_1')
    ],4,'launch')
