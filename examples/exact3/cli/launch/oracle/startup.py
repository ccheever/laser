from replay import lit
import struct

def line(words):
    args=['exact',*words]
    text=b''
    offsets=[]
    for word in args:
        if text:text+=b' '
        offsets.append(4+4*len(args)+len(text))
        text+=word.encode()
    return struct.pack('<'+'I'*(1+len(args)),len(args),*offsets)+text

def replay():
    out=['''fn xl_route(line: Slice[u8],valid,unix: bool,target,first: u32) -> bool:
	facets fuel
	var s: FixedArray[u32,11]=fixed_new()
	let rc=xcli_entry(line:,valid:,unix:,edit s: s.as_mut_slice())
	return rc==first and s[1]==target and s[0]==first

fn xl_trace(target: u32,verb,host,path,trace: Slice[u8],problem,usage,own,reason: u32) -> bool:
	facets fuel
	var s: FixedArray[u32,11]=fixed_new()
	s[0]=1
	s[1]=target
	var op: u32=1
	var probes: u32=0
	for i in 0..<trace.len:
		var reply: u32=1
		var mode: u32=0
		if op==problem or (op==2 and problem!=2): reply=2
		if op==2 and problem==2: reply=1
		if op==10:
			probes+=1
			if problem!=10:
				if s[8]!=0 or probes==2: mode=64
		if op==7:
			op=xcli_parts(op:,reply:,mode:,verb:,host:,path:,error: b"",edit s: s.as_mut_slice())
		else:
			op=xcli_parts(op:,reply:,mode:,verb:,host:,path: b"d::tail",error: b"toolchain.browser-missing",edit s: s.as_mut_slice())
		if op!=as_u32(trace[i]): return false
		if op==10 and s[8]==0 and probes==1 and (s[6]!=2 or s[7]!=2): return false
		if op==14 and s[10]!=1: return false
	return s[3]==usage and s[4]==own and s[9]==reason

fn xl_constant(k: u32,want: Slice[u8]) -> bool:
	var dst: FixedArray[u8,128]=fixed_new()
	return xcli_part_text(key: k,edit dst: dst.as_mut_slice())==as_i64(want.len) and dst.as_slice().eq_at(0,want)
''']
    def case(key,expr):
        out.append(f'pub fn test_xcli_{key}() -> bool:\n\tfacets fuel\n\treturn {expr}\n')
    for i,(cmd,valid,unix,target,first) in enumerate([
        ('',1,1,20,20),('--session a d',1,1,21,21),('--session a d',1,0,20,20),
        ('--static-web bad',1,1,22,1),('--static-web bad',0,1,22,22),
        ('dev-preflight',1,1,23,23),('tui dev',1,1,24,24),
        ('--json open web /',1,1,20,1),('open web /',1,0,20,20),
        ('studio declare',1,1,20,1),('verify',1,1,20,1),('--json dev',1,0,20,1),
        ('build',1,0,20,1),('dev',0,1,20,20),('help dev',1,1,20,20)
    ]):
        case('route_'+str(i),f'xl_route(line: {lit(line(cmd.split()))},valid: {str(bool(valid)).lower()},unix: {str(bool(unix)).lower()},target: {target},first: {first})')
    for i,(target,verb,host,path,problem,steps,usage,own,reason) in enumerate([
        (20,'dev','ios','',0,[3,4,5,11,20],1,1,0),
        (20,'dev','macos','',0,[3,4,5,11,20],0,1,0),
        (20,'build','web','',0,[2,3,4,5,11,20],1,1,0),
        (20,'build','','',2,[2,4,5,11,20],0,0,0),
        (20,'build','ios','',0,[2,3,4,5,11,20],0,1,0),
        (20,'open','web','browser',0,[3,4,5,7,8,10,10,11,20],4,1,0),
        (20,'open','web','./browser',0,[3,4,5,7,10,11,20],4,1,0),
        (20,'open','web','/browser',10,[3,4,5,7,10,12,13,14,15],4,1,6),
        (20,'open','web','browser',10,[3,4,5,7,8,10,10,10,12,13,14,15],4,1,6),
        (20,'open','web','',7,[3,4,5,7,12,13,14,15],4,1,5),
        (20,'open','web','',3,[3,4,5,11,20],0,0,0),
        (20,'verify','','',4,[3,4,20],0,1,0),
        (20,'studio declare','','',5,[3,4,5,13,14,15],0,1,0),
        (22,'','','',1,[4,5,6,11,22],1,0,0),
        (22,'','','',6,[4,5,6,11,22],0,0,0),
        (20,'verify','','',11,[3,4,5,11,13,14,15],0,1,0),
        (20,'dev','web','',1,[4,5,11,20],0,0,0),
        (20,'build','','',0,[2,3,4,5,11,20],1,1,0)
    ]):
        case('parts_'+str(i),f'xl_trace(target: {target},verb: {lit(verb)},host: {lit(host)},path: {lit(path)},trace: {lit(bytes(steps))},problem: {problem},usage: {usage},own: {own},reason: {reason})')
    for i,text in enumerate(['app.contract','EXACT_TOOLCHAIN_ROOT','CHROME','PATH','set CHROME to an installed Chrome or Chromium executable','CHROME names no executable; set it to an installed Chrome or Chromium','No browser started.','web','an installed browser is required'],1):
        case('key_'+str(i),f'xl_constant(k: {i},want: {lit(text)})')
    return '\n'.join(out)+'\n'

def mutations(run,body,tests):
    from batch import refuse
    seeds=[
        ('session entry','s[1]=21','s[1]=20','route_1'),
        ('static probe','if s[1]==22: s[2]=1','if s[1]==22: s[2]=0','route_3'),
        ('native decoding','if valid:','if not valid:','route_4'),
        ('tui','b"tui"','b"TUI"','route_6'),
        ('first positional','if not xl_value','if xl_value','route_7'),
        ('application','s[4]=1','s[4]=0','parts_0'),
        ('dev host','b"macos"','b"iOS"','parts_1'),
        ('plan','if build: s[0]=2','if build: s[0]=3','parts_3'),
        ('separator','path[p]!=58','path[p]!=59','parts_5'),
        ('permission','mode&73','mode&9','parts_6'),
        ('browser failure','s[9]=5','s[9]=6','parts_9'),
        ('external refusal','b"toolchain.browser-missing"','b"bad"','parts_12'),
        ('manifest root','EXACT_TOOLCHAIN_ROOT','EXACT_TOOLCHAIN_PATH','key_2')
    ]
    return refuse(run,body,tests,['entry'],seeds,5,'launch')
