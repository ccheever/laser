from pathlib import Path

def literal(s):
    if isinstance(s,str):
        s=s.encode()
    return 'b"'+''.join('\\x%02x'%x for x in s)+'"'

def tests():
    text=Path("oracle/private.lsrk").read_text()
    for i,line in enumerate(Path("oracle/vectors.tsv").read_text().splitlines()):
        kind,*args=line.split('\t')
        text+=f'\n@export_abi\npub fn test_ce_inspect_{kind}_{i}() -> bool:\n'
        if kind=="place":
            file,row,col,expected=args
            size=len(expected.encode())
            text+=f"""	var dst: FixedArray[u8,{size}]=fixed_new()
	let n=ce_place_fmt(file:{literal(file)},line:{row},col:{col},edit dst:dst.as_mut_slice())
	return n=={size} and dst.as_slice().eq_at(0,{literal(expected)})
"""
        elif kind=="image": text+=image(args,i)
        else:
            raise ValueError(kind)
    return text+parse_tests()+Path('oracle/runtime.lsrk').read_text()+Path('oracle/publication.lsrk').read_text()+Path('oracle/selection.lsrk').read_text()+Path('oracle/compile.lsrk').read_text()+Path('oracle/ledger.lsrk').read_text()+Path('oracle/catalog.lsrk').read_text()+Path('oracle/walk.lsrk').read_text()+''.join(Path('oracle',name+'.lsrk').read_text() for name in ('loans','styles','subjects'))

# The adapter's assembly loop, in K: each part comes from the frame, the URL
# or the plan fragment and is copied by ce_inspect_chunk at the next offset.
JOIN="""
fn ce_inspect_image_piece(src: Slice[u8], first, count: u64, edit dst: Slice[u8], at: u32) -> u32:
	if first>as_u64(src.len) or count>as_u64(src.len)-first: return 4294967295
	if at>dst.len or count>as_u64(dst.len-at): return 4294967295
	let n=as_u32(count)
	if not ce_inspect_chunk(src:src.tail(as_u32(first)).take(n),edit dst:dst.tail_mut(at).take_mut(n)): return 4294967295
	return at+n

fn ce_inspect_image_join(frame, url, plan: Slice[u8], edit parts: Slice[CeInspectPart], edit dst: Slice[u8]) -> bool:
	if parts.len!=5: return false
	var at: u32=0
	for i in 0..<5:
		let source=parts[i].source
		if source==0: at=ce_inspect_image_piece(src:frame,first:parts[i].first,count:parts[i].count,edit dst:,at:)
		else:
			if source==1: at=ce_inspect_image_piece(src:url,first:parts[i].first,count:parts[i].count,edit dst:,at:)
			else:
				if source!=2: return false
				at=ce_inspect_image_piece(src:plan,first:parts[i].first,count:parts[i].count,edit dst:,at:)
		if at==4294967295: return false
	return at==dst.len
"""

NAMES='seeds width height font url posture cols rows separating present keyboard rooted back opened session work generation turn native acked flight stamp queue intents messages'.split()
LIMIT=(1<<63)-1

def call(values,frame='frame.as_mut_slice()',result='r.as_mut_slice()',parts='parts.as_mut_slice()',limit=LIMIT):
    values=dict(zip(NAMES,values))
    url,plan=values.pop('url'),values.pop('session')
    order=NAMES[:NAMES.index('url')]+['url']+NAMES[NAMES.index('url')+1:NAMES.index('session')]+['plan']+NAMES[NAMES.index('session')+1:]+['limit']
    values.update(url=len(url),plan=len(plan),limit=limit)
    args=', '.join(f'{k}:{values[k]}' for k in order)
    return f'ce_canonical({args}, edit frame:{frame}, edit result:{result}, edit parts:{parts})'

def image(args,i):
    data,plan,hexdata,items,size,violations,opaque=args
    values=data.split(' ')
    assert len(NAMES)==len(values)
    events={'':0,'Host.flight':1,'Ledger.queue':2,'Host.flight,Ledger.queue':513}[violations]
    events+= {'':0,'CoreEngine.native':196608}[opaque]
    url,session=bytes.fromhex(values[4]),bytes.fromhex(values[14])
    values[4],values[14]=url,session
    # The vector holds the plan's own count; K supplies Rust's start.
    plan_work=values[15]
    values[15]=f'ce_inspect_work_start()+{plan_work}'
    text=f"""	var frame: FixedArray[u8,75]=fixed_new()
	var r: FixedArray[u64,3]=fixed_new()
	var parts: FixedArray[CeInspectPart,5]=fixed_new()
	var dst: FixedArray[u8,{size}]=fixed_new()
	if ce_inspect_plan_options(seeds:{values[0]},opened:{values[13]})!={plan}: return false
	if {call(values)}!=0: return false
	if r[0]!={size} or r[1]!={items} or r[2]!={events}: return false
	if not ce_inspect_image_join(frame:frame.as_slice(),url:{literal(url)},plan:{literal(session)},edit parts:parts.as_mut_slice(),edit dst:dst.as_mut_slice()): return false
	return dst.as_slice().eq_at(0,{literal(bytes.fromhex(hexdata))})
"""
    if i==20:
        # Each refusal on both sides of its guard. A refusal leaves the
        # frame and results untouched.
        assert values[13]=='true' and values[0]=='0' and plan_work=='17' and not url
        n=int(size)-len(session)
        values[4]=url=b'abc'
        text+=JOIN
        text+="\n@export_abi\npub fn test_ce_inspect_canonical_refuse() -> bool:\n"
        text+='\tvar frame: FixedArray[u8,75]=fixed_new()\n\tvar r: FixedArray[u64,3]=fixed_new()\n\tvar parts: FixedArray[CeInspectPart,5]=fixed_new()\n\tvar short: FixedArray[CeInspectPart,4]=fixed_new()\n\tframe[0]=99\n'
        def expect(status,**change):
            v=dict(zip(NAMES,values))
            kw={}
            for k,x in change.items():
                if k in ('frame','result','parts','limit'): kw[k]=x
                else: v[k]=x
            return f'\tif {call([v[k] for k in NAMES],**kw)}!={status}: return false\n'
        text+=expect(1,frame=f'frame.as_mut_slice().take_mut({n-1})')
        text+=expect(1,result='r.as_mut_slice().take_mut(2)')
        text+=expect(1,parts='short.as_mut_slice()')
        text+=expect(2,opened='false')
        text+=expect(2,opened='false',session=b'',work=0)
        text+=expect(2,opened='false',session=b'',work=2)
        text+=expect(2,opened='false',session=b'')
        text+=expect(1,seeds=1,frame=f'frame.as_mut_slice().take_mut({n+11})')
        text+=expect(1,seeds=2,frame=f'frame.as_mut_slice().take_mut({n-4})')
        total=n+len(url)+len(session)
        text+=expect(3,limit=total-1)
        text+=expect(3,url=b'',session=b'',limit=n-1)
        text+=expect(3,limit=len(url)-1)
        text+=expect(3,limit=len(url)+len(session)-1)
        text+='\tif frame[0]!=99 or r[0]!=0 or parts[0].count!=0: return false\n'
        # Exactly at each bound the image is laid out.
        text+=expect(0,limit=total,frame=f'frame.as_mut_slice().take_mut({n})')
        text+=expect(0,seeds=1,frame=f'frame.as_mut_slice().take_mut({n+12})')
        text+=expect(0,seeds=2,frame=f'frame.as_mut_slice().take_mut({n-3})')
        text+=expect(0,limit=total)
        text+=f'\tif r[0]!={total} or parts[4].count!={n-24-12}: return false\n'
        text+=expect(0,opened='false',session=b'',work=1)
        text+='\tif r[1]!=1 or ce_inspect_work_start()!=1: return false\n'
        # A plan count at the top of u64 is passed through, never refused.
        text+=expect(0,work=18446744073709551615)
        text+='\treturn r[1]==18446744073709551615\n'
        text+=SEGMENTS
    return text

# Lengths far past one K slice, laid out exactly. Only the frame is real.
SEGMENTS="""
@export_abi
pub fn test_ce_inspect_canonical_parts() -> bool:
	var frame: FixedArray[u8,75]=fixed_new()
	var r: FixedArray[u64,3]=fixed_new()
	var parts: FixedArray[CeInspectPart,5]=fixed_new()
	let big: u64=4294967227
	if ce_canonical(seeds:0,width:1,height:2,font:3,url:1,posture:4,cols:5,rows:6,separating:true,present:true,keyboard:7,rooted:true,back:true,opened:true,plan:big,work:17,generation:8,turn:9,native:false,acked:false,flight:true,stamp:true,queue:3,intents:4,messages:5,limit:9223372036854775807,edit frame:frame.as_mut_slice(),edit result:r.as_mut_slice(),edit parts:parts.as_mut_slice())!=0: return false
	if r[0]!=4294967291 or r[1]!=17 or r[2]!=513: return false
	if parts[0].source!=0 or parts[0].first!=0 or parts[0].count!=24: return false
	if parts[1].source!=1 or parts[1].first!=0 or parts[1].count!=1: return false
	if parts[2].source!=0 or parts[2].first!=24 or parts[2].count!=12: return false
	if parts[3].source!=2 or parts[3].first!=0 or parts[3].count!=big: return false
	if parts[4].source!=0 or parts[4].first!=36 or parts[4].count!=27: return false
	if not frame.as_slice().eq_at(16,b"\\x01\\x00\\x00\\x00\\x00\\x00\\x00\\x00\\x01\\x04\\x05\\x06\\x01\\x01\\x07\\x00\\x00\\x00\\x03\\x01\\x00\\x01\\x01"): return false
	frame[48]=7
	frame[49]=7
	frame[50]=7
	if ce_canonical(seeds:1,width:1,height:2,font:3,url:4294967297,posture:4,cols:1,rows:6,separating:false,present:false,keyboard:7,rooted:false,back:true,opened:false,plan:0,work:1,generation:8,turn:9,native:true,acked:true,flight:true,stamp:true,queue:0,intents:4,messages:5,limit:9223372036854775807,edit frame:frame.as_mut_slice(),edit result:r.as_mut_slice(),edit parts:parts.as_mut_slice())!=0: return false
	if r[0]!=4294967297+75 or r[1]!=1 or r[2]!=196608: return false
	if parts[1].count!=4294967297 or parts[3].count!=0 or parts[4].first!=36 or parts[4].count!=39: return false
	if not frame.as_slice().eq_at(16,b"\\x01\\x00\\x00\\x00\\x01\\x00\\x00\\x00\\x00\\x04\\x01\\x06\\x00\\x00\\x07\\x00\\x00\\x00\\x02\\x00\\x08\\x00\\x00\\x00\\x09"): return false
	if not frame.as_slice().eq_at(48,b"\\x00\\x00\\x00\\x00\\x00\\x00\\x00\\x00\\x00\\x00\\x00\\x04"): return false
	return ce_canonical(seeds:1,width:1,height:2,font:3,url:9223372036854775807-74,posture:4,cols:1,rows:6,separating:false,present:false,keyboard:7,rooted:false,back:true,opened:false,plan:0,work:1,generation:8,turn:9,native:true,acked:true,flight:true,stamp:true,queue:0,intents:4,messages:5,limit:9223372036854775807,edit frame:frame.as_mut_slice(),edit result:r.as_mut_slice(),edit parts:parts.as_mut_slice())==3

@export_abi
pub fn test_ce_inspect_canonical_chunk() -> bool:
	var dst: FixedArray[u8,4]=fixed_new()
	if ce_inspect_chunk(src:b"abc",edit dst:dst.as_mut_slice().take_mut(2)): return false
	if ce_inspect_chunk(src:b"abc",edit dst:dst.as_mut_slice()): return false
	if dst[0]!=0 or not ce_inspect_chunk(src:b"",edit dst:dst.as_mut_slice().take_mut(0)): return false
	if not ce_inspect_chunk(src:b"\\xff\\x00b",edit dst:dst.as_mut_slice().take_mut(3)): return false
	return dst.as_slice().eq_at(0,b"\\xff\\x00b\\x00")
"""

def parse_tests():
    text=''
    for i,line in enumerate(Path('oracle/parser.tsv').read_text().splitlines()):
        kind,data,*vals=line.split('\t')
        text+=f'\n@export_abi\npub fn test_ce_inspect_{kind}_{i}() -> bool:\n'
        if kind=='event':
            text+=f'\treturn ce_inspect_event(tag:{data})=={vals[0]}\n'
            continue
        src=literal(bytes.fromhex(data))
        if kind=='decl':
            tag,file,row,col=vals
            expected=bytes.fromhex(file) if file!='-' else b''
            n=len(expected) if file!='-' else -2
            text+=f"""	var dst: FixedArray[u8,128]=fixed_new()
	var loc: FixedArray[u32,2]=fixed_new()
	if ce_declared(json:{src},kind:{tag},name:b"x",edit file:dst.as_mut_slice(),edit place:loc.as_mut_slice())!={n}: return false
	return loc[0]=={row} and loc[1]=={col} and dst.as_slice().eq_at(0,{literal(expected)})
"""
        elif kind=='keys':
            caller,count,files=vals
            text+=f"""	var dst: FixedArray[u8,128]=fixed_new()
	var ends: FixedArray[u32,16]=fixed_new()
	var id: FixedArray[u64,1]=fixed_new()
	if ce_inspect_keys(address:{src},edit keys:dst.as_mut_slice(),edit ends:ends.as_mut_slice(),edit instance:id.as_mut_slice())!={count}: return false
"""
            pos=0
            if int(count)>0:
                assert len(files.split(','))==int(count)
                for j,f in enumerate(files.split(',')):
                    word=bytes.fromhex(f)
                    text+=f'\tif ends[{j}]!={pos+len(word)} or not dst.as_slice().eq_at({pos},{literal(word)}): return false\n'
                    pos+=len(word)
            text+=f'\treturn id[0]=={caller}\n'
        else:
            raise ValueError(kind)
    return text

def captured():
    import json
    text=''
    rows=[line.split('\t') for line in Path('oracle/capture.tsv').read_text().splitlines() if line.split('\t')[0] not in ('decl','detail','schema')]
    inputs=Path('oracle/inputs.tsv').read_text().splitlines()
    assert len(rows)==len(inputs)
    for i,(r,data) in enumerate(zip(rows,inputs)):
        case,phase,seeds,hexdata,opaque,events,items,size=r
        args=data.split(' ')
        assert args[0]==seeds
        plan=(32|(int(seeds)&1)|((int(seeds)&60)>>1)) if args[13]=='true' else 0
        assert json.loads(opaque)==(['Core.seed_opaque'] if plan&8 else [])
        text+=f'\n@export_abi\npub fn test_ce_inspect_live_{phase}_{i}() -> bool:\n'
        text+=image((data,plan,hexdata,items,size,','.join(json.loads(events)),''),-1)
    return text
