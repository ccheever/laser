import json
from pathlib import Path
from queue import literal
from native import dependencies, native, schedules


def packet_test(raw):
    all_rows=list(map(json.loads,raw.splitlines()))
    spec,reason,*rows=all_rows[7:]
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
    import re
    reasons={v:int(k) for k,v in re.findall(r'(\d+) => "([^"]+)"',Path("oracle/adapter/source.rs").read_text())}
    prior=0
    for i,(op,data,err,tag,lease) in enumerate(rows[4:],1):
        if op<=6:
            tests+=f"\tif ch_source(op: {op}, data: {literal(data)}, text: false, light: false, edit h: h.as_mut_slice())!={reasons[err]}: return {i}\n"
        else:
            cmd=reasons.get(err,7 if op==12 else (9 if prior!=lease else 23))
            tests+=f"\tif ch_view(port: port.as_slice(), op: {op}, data: {literal(data)}, edit h: h.as_mut_slice())!={cmd}: return {i}\n"
            if cmd in [7,9]:
                outcome=3 if err else (1 if tag else 0)
                tests+=f"\tif ch_packet(edit port: port.as_mut_slice(), command: {cmd}, outcome: {outcome}, request: h[5], lease: {lease if tag else 0})!={48 if err else tag or 23}: return {i}\n"
            tests+=f"\tif port[1]!={lease}: return {i}\n"
        prior=lease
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
    return tests


def portable(d,run,rustc,env,root,libs,laser,verify,replay):
    path=root/"store/collection-host/src"
    env.update(SOURCE=str(path/"source.rs"), VIEW=str(path/"view.rs"),SCHEMA=str(path/"schema.rs"))
    run(*rustc,"oracle/packets.rs",*dependencies(libs),'--cfg','target_arch="wasm32"','-Aexplicit_builtin_cfgs_in_flags',"-o",d/"packets")
    raw=run(d/"packets")
    assert raw==Path("oracle/packets.jsonl").read_text()
    code="\n".join(Path(f).read_text() for f in Path("oracle/order").read_text().split())+"\n"
    src=d/"source.lsrk"
    src.write_text(code)
    proof=verify(src)
    run(laser,"build",src,"--lean","--release","--emit-abi",d/"so","--static-lib",d/"libsource.a")
    tests=packet_test(raw)+Path("oracle/directives.lsrk").read_text()
    seeds=[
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
