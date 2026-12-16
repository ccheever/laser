import json
from pathlib import Path
from queue import literal
from publication import source_code
from native import dependencies, native, schedules


def packet_test(raw):
    all_rows=list(map(json.loads,raw.splitlines()))
    spec,reason,*rows,low,high,maximum,bare=all_rows[7:]
    assert reason=="declare collection 999 listed by source 1"
    tests="""pub fn test_ch_descriptor() -> bool:
	var spec: FixedArray[u32, 24]=fixed_new()
	var h: FixedArray[u64, 128]=fixed_new()
	if ch_schema(edit spec: spec.as_mut_slice(), text: false)!=24: return false
"""
    for i,x in enumerate(spec):
        tests+=f"\tif spec[{i}]!={x}: return false\n"
    tests+="""	if ch_build(target: b"native", binding: 1, edit h: h.as_mut_slice())!=0: return false
	if ch_build(target: b"wasm32-unknown-unknown", binding: 1, edit h: h.as_mut_slice())!=12884901888: return false
	if ch_build(target: b"native", binding: 999, edit h: h.as_mut_slice())!=110: return false
	return h[2]==1 and h[3]==999

pub fn test_ch_replies() -> bool:
	var dst: FixedArray[u8, 20]=fixed_new()
"""
    for r,(action,a,b) in zip(rows[:4],[(22,0x123456789abcdef,0),(18,0,0),(20,0,0),(19,1048577,1048576)]):
        tests+=f"\tif ch_reply(action: {action}, a: {a}, b: {b}, edit dst: dst.as_mut_slice())!={len(r)}: return false\n"
        for i,x in enumerate(r):
            tests+=f"\tif dst[{i}]!={x}: return false\n"
    tests+="""	return true

pub fn test_ch_messages() -> u32:
	var h: FixedArray[u64, 256]=fixed_new()
	var port: FixedArray[u64, 2]=fixed_new()
"""
    oversize=rows[4]
    tests+="\tvar dst: FixedArray[u8, 320]=fixed_new()\n"
    commands=[33,34,35,36,37,38,39,40,41,44,42,47,45,46,43,7,7,8,15,10,23,23,9,23,23,7,9]
    assert len(rows[5:])==len(commands)
    for i,((op,data,err,tag,lease,answer),cmd) in enumerate(zip(rows[5:],commands),1):
        if op<=6:
            tests+=f"\tif ch_source(op: {op}, data: {literal(data)}, text: false, light: false, edit h: h.as_mut_slice())!={cmd}: return {i}\n"
        else:
            if op==15:
                tests+=f"\tif ch_take(port: port.as_slice(), edit h: h.as_mut_slice())!={cmd}: return {i}\n"
            else:
                tests+=f"\tif ch_view(port: port.as_slice(), op: {op}, data: {literal(data)}, edit h: h.as_mut_slice())!={cmd}: return {i}\n"
            if cmd in [7,8,9,10,15]:
                kind=2 if err else (1 if tag else 0)
                body=[23] if err else answer[2:]
                status=87 if err else (len(answer)<<32 if answer else 23)
                tests+=f"\tif ch_view_finish(edit port: port.as_mut_slice(), command: {cmd}, request: h[5], result: {kind}, body: {literal(body)}, edit dst: dst.as_mut_slice(), edit h: h.as_mut_slice())!={status}: return {i}\n"
                if answer:
                    tests+=f"\tif true:\n\t\tif not dst.as_slice().eq_at(0, {literal(answer)}): return {i}\n"
            tests+=f"\tif ch_lease(port.as_slice())!={lease}: return {i}\n"
        if err:
            tests+=f"\tif ch_reason(code: {87 if cmd==7 else cmd}, edit dst: dst.as_mut_slice())!={len(err)}: return {i}\n"
            tests+=f"\tif true:\n\t\tif not dst.as_slice().eq_at(0, {literal(err.encode())}): return {i}\n"
    tests+=f"\tif ch_view_finish(edit port: port.as_mut_slice(), command: 8, request: 0, result: 2, body: {literal(oversize[2:])}, edit dst: dst.as_mut_slice(), edit h: h.as_mut_slice())!={len(oversize)<<32}: return 22\n"
    tests+=f"\tif not dst.as_slice().eq_at(0, {literal(oversize)}): return 23\n"
    tests+="""	return 0

pub fn test_ch_applies() -> bool:
	var h: FixedArray[u64, 256]=fixed_new()
	var dst: FixedArray[u8, 64]=fixed_new()
"""
    for mode,b,light,action,reply in all_rows[:7]:
        cmd=[2,2,2,2,13,32,14][mode]
        tests+=f"\tif ch_source(op: 2, data: {literal(b)}, text: false, light: {str(light).lower()}, edit h: h.as_mut_slice())!={cmd}: return false\n"
        if cmd==32:
            continue
        if cmd==14:
            tests+="\tif ch_apply(command: 14, outcome: 0, commit: 0)!=2: return false\n"
            cmd=2
        outcome=[0,2,4,0,1,0,0][mode]
        commit=[1,0,0,2,0,0,1][mode]
        tests+=f"\tif ch_apply(command: {cmd}, outcome: {outcome}, commit: {commit})!={action}: return false\n"
        if action==21:
            tests+=f"\tif ch_record_reply(tag: 10, text: false, body: {literal(reply[2:])}, edit dst: dst.as_mut_slice(), edit h: h.as_mut_slice())!={len(reply)<<32}: return false\n"
        else:
            tests+=f"\tif ch_reply(action: {action}, a: {1048577 if action==19 else 1}, b: 1048576, edit dst: dst.as_mut_slice())!={len(reply)}: return false\n"
        for i,x in enumerate(reply):
            tests+=f"\tif dst[{i}]!={x}: return false\n"
    tests+="""	if ch_apply(command: 14, outcome: 1, commit: 0)!=17: return false
	if ch_apply(command: 14, outcome: 2, commit: 0)!=18: return false
	if ch_apply(command: 14, outcome: 3, commit: 0)!=16: return false
	if ch_apply(command: 13, outcome: 0, commit: 0)!=32: return false
	if ch_apply(command: 2, outcome: 4, commit: 2)!=19: return false
	if ch_apply(command: 2, outcome: 0, commit: 0)!=16: return false
	return ch_source(op: 2, data: b"", text: false, light: false, edit h: h.as_mut_slice().take_mut(4))==63
"""
    fields,absent,found,hole,loaded,committed,resume=bare
    tests+="""
pub fn test_ch_bare() -> bool:
	var dst: FixedArray[u8, 64]=fixed_new()
	var h: FixedArray[u64, 128]=fixed_new()
	var c: FixedArray[u64, 3]=fixed_new()
"""
    for cmd,present,data,reply in [(1,False,[],absent),(1,True,fields,found),(4,False,[],hole),(4,True,[],loaded)]:
        tests+=f"\tif ch_bare(command: {cmd}, present: {str(present).lower()}, shape: 1, version: 1, fields: {literal(data)}, edit dst: dst.as_mut_slice(), edit h: h.as_mut_slice())!={len(reply)<<32}: return false\n"
        tests+=f"\tif true:\n\t\tif not dst.as_slice().eq_at(0, {literal(reply)}): return false\n"
    for capacity,heap,status in [(len(found)-1,128,61),(len(found),128,len(found)<<32),(len(found),4,13)]:
        tests+=f"\tif ch_bare(command: 1, present: true, shape: 1, version: 1, fields: {literal(fields)}, edit dst: dst.as_mut_slice().take_mut({capacity}), edit h: h.as_mut_slice().take_mut({heap}))!={status}: return false\n"
    tests+=f"\tif ch_record_reply(tag: 9, text: false, body: {literal(resume[2:])}, edit dst: dst.as_mut_slice(), edit h: h.as_mut_slice())!={len(resume)<<32}: return false\n"
    tests+=f"\tif true:\n\t\tif not dst.as_slice().eq_at(0, {literal(resume)}): return false\n"
    tests+=f"\tif ch_lifetime(op: 27, phase: 2, success: true, commit: 0)!={int(committed)}: return false\n"
    tests+="""	if ch_batch_result(over: true, a: 1048577, b: 1048576, edit commit: c.as_mut_slice())!=3: return false
	if c[0]!=2 or c[1]!=1048577 or c[2]!=1048576: return false
	if ch_lifetime(op: 24, phase: 1, success: false, commit: 0)!=51: return false
	if ch_lifetime(op: 26, phase: 0, success: true, commit: 0)!=26: return false
	if ch_lifetime(op: 27, phase: 1, success: false, commit: 0)!=28: return false
	if ch_lifetime(op: 27, phase: 2, success: false, commit: 1)!=1: return false
	if ch_lifetime(op: 27, phase: 2, success: true, commit: 2)!=0: return false
	if ch_applied(command: 2, variant: 2, refusal: 20, commit: 0)!=20: return false
	if ch_applied(command: 14, variant: 2, refusal: 15, commit: 0)!=18: return false
	if ch_applied(command: 14, variant: 2, refusal: 20, commit: 0)!=16: return false
	if ch_bare(command: 1, present: true, shape: 1, version: 1, fields: b"", edit dst: dst.as_mut_slice(), edit h: h.as_mut_slice())!=53: return false
	return ch_bare(command: 1, present: false, shape: 0, version: 0, fields: b"", edit dst: dst.as_mut_slice().take_mut(0), edit h: h.as_mut_slice())==61
"""
    tests+="""
pub fn test_ch_direct_reads() -> bool:
	var h: FixedArray[u64, 256]=fixed_new()
	var port: FixedArray[u64, 2]=fixed_new()
	var dst: FixedArray[u8, 80]=fixed_new()
	port[0]=77
	port[1]=99
"""
    for view,op,data,msg in map(json.loads,Path("oracle/direct.jsonl").read_text().splitlines()):
        read="ch_view(port: port.as_slice(), " if view else "ch_read("
        tests+=f"\tif true:\n\t\tlet cmd={read}op: {op}, data: {literal(data)}, edit h: h.as_mut_slice())\n"
        tests+=f"\t\tif ch_reason(code: cmd, edit dst: dst.as_mut_slice())!={len(msg)}: return false\n"
        tests+=f"\t\tif not dst.as_slice().eq_at(0, {literal(msg.encode())}): return false\n"
    tests+="\treturn port[0]==77 and port[1]==99\n"
    tests+="""
pub fn test_ch_pages() -> bool:
	var h: FixedArray[u64, 896]=fixed_new()
"""
    for valid,data in map(json.loads,Path("oracle/pages.jsonl").read_text().splitlines()):
        cmd=2 if valid else 13
        tests+=f"\tif ch_source(op: 2, data: {literal(data)}, text: false, light: false, edit h: h.as_mut_slice())!={cmd}: return false\n"
    tests+="\treturn true\n"
    ticket=next(data for _,op,data,_ in map(json.loads,Path("oracle/direct.jsonl").read_text().splitlines()) if op==6)
    batch=next(data for _,op,data,_ in map(json.loads,Path("oracle/direct.jsonl").read_text().splitlines()) if op==2)
    tests+=f"""
pub fn test_ch_caller_catalog() -> bool:
	var h: FixedArray[u64, 256]=fixed_new()
	var spec: FixedArray[u32, 24]=fixed_new()
	var dst: FixedArray[u8, 64]=fixed_new()
	if ch_schema(edit spec: spec.as_mut_slice(), text: false)!=24: return false
	if ch_read(op: 0, data: b"abc", edit h: h.as_mut_slice())!=33: return false
	if ch_source(op: 0, data: b"abcd", text: false, light: false, edit h: h.as_mut_slice())!=0: return false
	let used=h[0]
	if ch_read(op: 0, data: b"abcd", edit h: h.as_mut_slice())!=0 or h[0]!=used: return false
	if ch_record_schema(tag: 3, spec: spec.as_slice(), body: {literal(ticket[2:])}, edit dst: dst.as_mut_slice(), edit h: h.as_mut_slice())!={len(ticket)<<32}: return false
	if true:
		if not dst.as_slice().eq_at(0, {literal(ticket)}): return false
	if ch_record_schema(tag: 3, spec: spec.as_slice(), body: {literal(ticket[2:-1])}, edit dst: dst.as_mut_slice(), edit h: h.as_mut_slice())=={len(ticket)<<32}: return false
	if ch_read(op: 0, data: b"abcde", edit h: h.as_mut_slice())!=34: return false
	if ch_read(op: 1, data: b"abcd", edit h: h.as_mut_slice())!=35: return false
	if ch_batch_schema(spec: spec.as_slice(), data: {literal(batch)}, light: false, edit h: h.as_mut_slice())!=2: return false
	if ch_batch_schema(spec: spec.as_slice(), data: {literal(batch)}, light: true, edit h: h.as_mut_slice())!=14: return false
	if ch_batch_schema(spec: spec.as_slice(), data: b"", light: true, edit h: h.as_mut_slice().take_mut(7))!=63: return false
	if ch_batch_schema(spec: spec.as_slice().take(1), data: b"", light: false, edit h: h.as_mut_slice())!=32: return false
	if ch_record_schema(tag: 9, spec: spec.as_slice(), body: {literal(resume[2:])}, edit dst: dst.as_mut_slice(), edit h: h.as_mut_slice())!={len(resume)<<32}: return false
	if true:
		if not dst.as_slice().eq_at(0, {literal(resume)}): return false
	if ch_record_schema(tag: 9, spec: spec.as_slice(), body: b"", edit dst: dst.as_mut_slice(), edit h: h.as_mut_slice().take_mut(7))!=13: return false
	if ch_record_schema(tag: 9, spec: spec.as_slice().take(1), body: b"", edit dst: dst.as_mut_slice(), edit h: h.as_mut_slice())!=2: return false
	if ch_record_schema(tag: 99, spec: spec.as_slice(), body: b"", edit dst: dst.as_mut_slice(), edit h: h.as_mut_slice())!=3: return false
	if ch_record_schema(tag: 9, spec: spec.as_slice(), body: {literal(resume[2:]+[1])}, edit dst: dst.as_mut_slice(), edit h: h.as_mut_slice())!=4: return false
	return ch_record_schema(tag: 9, spec: spec.as_slice(), body: b"", edit dst: dst.as_mut_slice(), edit h: h.as_mut_slice())!=0
"""
    tests+="""
pub fn test_ch_engine_edges() -> bool:
	var h: FixedArray[u64, 256]=fixed_new()
	var port: FixedArray[u64, 2]=fixed_new()
	var dst: FixedArray[u8, 320]=fixed_new()
"""
    for lease,answer in [low,high,maximum]:
        tests+=f"\tif ch_view_finish(edit port: port.as_mut_slice(), command: 7, request: 17, result: 1, body: {literal(answer[2:])}, edit dst: dst.as_mut_slice(), edit h: h.as_mut_slice())!={len(answer)<<32}: return false\n"
        tests+=f"\tif ch_lease(port.as_slice())!={lease}: return false\n"
        tests+=f"\tif true:\n\t\tif not dst.as_slice().eq_at(0, {literal(answer)}): return false\n"
    for n in (15,16,17):
        tests+=f"\tif ch_view_finish(edit port: port.as_mut_slice(), command: 7, request: {n}, result: 1, body: {literal(high[1][2:2+n])}, edit dst: dst.as_mut_slice(), edit h: h.as_mut_slice())!=50: return false\n"
        # Open installs the decoded lease before the rest of the record is encoded.
        tests+=f"\tif port[0]!={17 if n<16 else n} or port[1]!={maximum[0] if n<16 else high[0]}: return false\n"
    for data,expected in [(fields[:-1],53),(fields,len(found)<<32),(fields+[0],53)]:
        tests+=f"\tif ch_bare(command: 1, present: true, shape: 1, version: 1, fields: {literal(data)}, edit dst: dst.as_mut_slice(), edit h: h.as_mut_slice())!={expected}: return false\n"
    for request,cmd in [(0,23),(1,9)]:
        tests+=f"\tport[0]={request}\n"
        tests+=f"\tif ch_view(port: port.as_slice(), op: 11, data: {literal(request.to_bytes(8,'big'))}, edit h: h.as_mut_slice())!={cmd}: return false\n"
    tests+="\treturn true\n"
    return tests+Path("oracle/source-guards.lsrk").read_text()


def portable(d,run,rustc,env,root,libs,laser,verify,replay):
    path=root/"store/collection-host/src"
    env.update(SOURCE=str(path/"source.rs"), VIEW=str(path/"view.rs"),SCHEMA=str(path/"schema.rs"))
    run(*rustc,"oracle/packets.rs",*dependencies(libs),'--cfg','target_arch="wasm32"','-Aexplicit_builtin_cfgs_in_flags',"-o",d/"packets")
    raw=run(d/"packets")
    assert raw==Path("oracle/packets.jsonl").read_text()
    code=source_code()
    src=d/"source.lsrk"
    src.write_text(code)
    proof=verify(src)
    run(laser,"build",src,"--lean","--release","--emit-abi",d/"so","--static-lib",d/"libsource.a")
    tests=packet_test(raw)+Path("oracle/directives.lsrk").read_text()
    seeds=[
        ("if data.len<4: return 33", "if data.len<3: return 33"),
        ("if commit==2: return CH_OVERSIZE\n\tif outcome==2: return CH_BUSY",
         "if outcome==2: return CH_BUSY\n\tif commit==2: return CH_OVERSIZE"),
        ("if outcome==4: return CH_UNCERTAIN\n\tif commit==1: return CH_PRICED",
         "if commit==1: return CH_PRICED\n\tif outcome==4: return CH_UNCERTAIN"),
        ("for i in 8..<16:\n\t\tlease=","for i in 9..<16:\n\t\tlease="),
        ("if h[1]!=0 or r.pos!=r.end: return 53","if h[1]!=0: return 53"),
        ("result!=1 or body.len<16","result!=1 or body.len<17"),
        ("if id==0 or port[1]==0","if port[1]==0"),
        ("if ca_cmp(h:, a: k, b: as_u32(h[bounds+1]))>=0: return ca_fail(edit h:, code: CA_PAGE)","if ca_cmp(h:, a: k, b: as_u32(h[bounds+1]))<0: return ca_fail(edit h:, code: CA_PAGE)"),
        ("a: prev, b: as_u32(h[base]))==0","a: prev, b: as_u32(h[base]))<0"),
        ('code==49: return ch_line(edit dst:, text: b"encode the view size refusal"', 'code==49: return ch_line(edit dst:, text: b"encode the view receipt"'),
        ("op!=CH_RESUME and op!=CH_LOOKUP","op!=CH_RESUME and op==CH_LOOKUP"),
        ("if h[1]!=0: return 42","if h[1]!=0: return 47"),
        ("dst[0]=as_u8(present)","dst[0]=0"),
        ("h[p+1]=as_u64(version)","h[p+1]=0"),
        ("if command==CH_COVERAGE or not present","if command==CH_COVERAGE or present"),
        ("commit[0]=2","commit[0]=1"),
        ("if commit==1: return 1","if commit==2: return 1"),
        ("if refusal==20: outcome=4","if refusal==19: outcome=4"),
        ("if refusal==15: outcome=2","if refusal==14: outcome=2"),
        ("if port[1]==0: return CH_EMPTY","if port[1]!=0: return CH_EMPTY"),
        ("return CH_CREDIT","return CH_MOVE_VIEW"),
        ("if op==CH_MOVE_VIEW: return CH_MOVE_VIEW","if op==CH_MOVE_VIEW: return CH_OPEN_VIEW"),
        ("body[0]!=22","body[0]!=23"),
        ("port[1]=lease","port[1]=0"),
        ("return 64+as_u64(body[0])","return 65+as_u64(body[0])"),
        ("supply a window demand","supply a different demand"),
        ("spec[n-1]=binding","spec[n-1]=1"),
        ("flags=3","flags=2"),
        ("if index==0: return ch_line","if index==4: return ch_line"),
        ("if light: return CH_PROBE","if light: return CH_APPLY_BATCH"),
        ("if commit==2: return CH_OVERSIZE","if commit==3: return CH_OVERSIZE"),
        ("if outcome==4: return CH_UNCERTAIN","if outcome==4: return CH_ANSWER"),
        ("if outcome==1: return CH_REPEATED","if outcome==1: return CH_INVALID"),
        ("if outcome==1: return CH_DEFER","if outcome==1: return CH_BUSY"),
        ("if commit==1: return CH_PRICED","if commit==1: return CH_ANSWER"),
        ("dst[3]=15","dst[3]=14"),
        ("id==0 or port[1]==0 or port[0]!=id","id==0 or port[1]==0"),
        ("if r.pos!=r.end: return 38","if r.pos!=r.end: return 37"),
    ]
    n=replay("messages",code+tests,seeds)
    native(d,run,rustc,env,root,libs)
    plan=run("cargo","run","--release","--offline","--locked","--quiet","-p","exact-collection-host","--example","collection-browser-schedules",cwd=root)
    count=schedules(d,run,rustc,env,root,libs,plan)
    return proof,dict(packet_rows=len(raw.splitlines()),mutations_rejected=n),count
