import json
from pathlib import Path
from queue import literal
from native import dependencies, native, schedules


def packet_test(raw):
    spec,reason,*rows=map(json.loads,raw.splitlines())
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
    return tests+"\treturn 0\n"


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
    tests=packet_test(raw)
    seeds=[
        ("spec[n-1]=binding","spec[n-1]=1"),
        ("flags=3","flags=2"),
        ("dst[3]=15","dst[3]=14"),
        ("id==0 or port[1]==0 or port[0]!=id","id==0 or port[1]==0"),
        ("if r.pos!=r.end: return 38","if r.pos!=r.end: return 37"),
    ]
    n=replay("messages",code+tests,seeds)
    native(d,run,rustc,env,root,libs)
    plan=run("cargo","run","--release","--offline","--locked","--quiet","-p","exact-collection-host","--example","collection-browser-schedules",cwd=root)
    count=schedules(d,run,rustc,env,root,libs,plan)
    return proof,dict(packet_rows=len(raw.splitlines()),mutations_rejected=n),count
