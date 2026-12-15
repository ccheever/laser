import json
from publication import worker_code
from pathlib import Path
from queue import literal


def worker(d,run,root,env,laser,verify,replay):
    run("cargo","build","--offline","--locked","--release","--target","wasm32-unknown-unknown",
        "-p","exact-collection-host","--lib","--example","projected-collection",cwd=root)
    raw=run("node","oracle/wasm.mjs",Path(env["CARGO_TARGET_DIR"])/"wasm32-unknown-unknown/release")
    assert raw==Path("oracle/worker.jsonl").read_text()
    details=run("node","oracle/wasm.mjs",Path(env["CARGO_TARGET_DIR"])/"wasm32-unknown-unknown/release","details")
    assert details==Path("oracle/details.jsonl").read_text()
    inputs=run("node","oracle/input.mjs",Path(env["CARGO_TARGET_DIR"])/"wasm32-unknown-unknown/release")
    assert inputs==Path("oracle/input.jsonl").read_text()
    code=worker_code()
    src=d/"worker.lsrk"
    src.write_text(code)
    proof=verify(src)
    tests=worker_tests(raw)
    n=replay("worker",code+"\n"+tests,[
        ("if status==0: staged[0]=0","if status!=0: staged[0]=0"),
        ("in offset..<size: dst[i]=0","in offset..<size: dst[i]=1"),
        ("if handle==0: return prior","if handle==0: return 0"),
        ("attach: not busy","attach: true"),
        ("if command==4:", "if command==5:"),
        ("open the byte store first", "open the Byte store first"),
        ("invalid byte store request", "invalid Byte store request"),
        ("if action==1: return ch_pending","if action==9: return ch_pending"),
        ("if action==2: return ch_pending","if action==9: return ch_pending"),
        ("effect==0 or raw[2]!=as_u64(effect)","effect==0 or raw[2]==as_u64(effect)"),
        ("state[CH_CHARGE]=price[0]","state[CH_CHARGE]=price[1]"),
        ("if cmd==12: state[20]=0","if cmd==12: state[20]=8"),
        ("return 16+cmd","return 15+cmd"),
        ("return 256+v","return 255+v"),
        ("if kind==7: return 7","if kind==7: return 0"),
        ("if action==2 and state[CH_OPENED]!=0","if action==1 and state[CH_OPENED]!=0"),
        ("root.len==20","root.len==19"),
        ("return ch_projected(b","return not ch_projected(b"),
        ("if op==10: n=17","if op==10: n=9"),
        ("data.len==5","data.len==4"),
        ("op<=12 and projected","op<=11 and projected"),
        ("publish matching Wasm","publish matching wasm"),
        ("state[CH_ATTACHED]=0\n\treturn error","state[CH_ATTACHED]=1\n\treturn error"),
        ("if state[CH_LOST]!=0","if state[CH_LOST]==2"),
        ("if error==20","if error==21"),
        ("prior^lease","prior|lease"),
        ("length>67108864","length>=67108864"),
        ("state[CH_TICKET]=as_u64(ticket)","state[CH_TICKET]=0"),
    ])
    counts={}
    for name in ["worker","messages"]:
        run(laser,"build",d/(name+".lsrk"),"--target=wasm32","--lean","--release","-o",d/(name+".wasm"))
        counts[name]=int(run("node","oracle/run.mjs",d/(name+".wasm")))
    return proof,dict(rows=len(raw.splitlines()),input_reuse=len(inputs.splitlines()),details=len(details.splitlines()),mutations_rejected=n,wasm=counts)


def worker_tests(raw):
    tests=Path("oracle/worker.lsrk").read_text()+"\npub fn test_ch_worker() -> bool:\n"
    details=[json.loads(line) for line in Path("oracle/details.jsonl").read_text().splitlines()]
    for row in map(json.loads,raw.splitlines()):
        if len(row)==3:
            proj,codepoint,text=row
            tests+=f"\tif not ch_check_template(code: {codepoint}, text: {literal(text.encode())}): return false\n"
        else:
            proj,op,tail,data,*values=row
            a,b,c,rejected,reported=details.pop(0)
            assert [a,b,c]==[proj,op,tail]
            args=", ".join(f"{key}: {value}" for key,value in zip("status step ticket result preparation receipt".split(),values))
            tests+=f"\tif not ch_closed(proj: {str(bool(proj)).lower()}, op: {op}, tail: {literal(tail)}, data: {literal(data)}, rejected: {literal(rejected.encode())}, reported: {literal(reported.encode())}, {args}): return false\n"
    tests+="\treturn true\n"
    assert not details
    return tests+Path("oracle/edges_worker.lsrk").read_text()+input_tests()


def input_tests():
    tests=Path("oracle/combined.lsrk").read_text()
    rows=list(map(json.loads,Path("oracle/input.jsonl").read_text().splitlines()))
    for root in [0,1]:
        tests+=f"""
pub fn test_ch_input_{root}() -> bool:
	var state: FixedArray[u64,24]=fixed_new()
	var raw: FixedArray[u64,5]=fixed_new()
	var port: FixedArray[u64,2]=fixed_new()
	var q: FixedArray[u64,17]=fixed_new()
	var nodes: FixedArray[u32,25]=fixed_new()
	var words: FixedArray[u64,5]=fixed_new()
	var buf: FixedArray[u8,16]=fixed_new()
	var staged: FixedArray[u32,1]=fixed_new()
	if ch_session(handle: 1, edit raw: raw.as_mut_slice(), edit state: state.as_mut_slice(), edit port: port.as_mut_slice(), edit q: q.as_mut_slice(), edit nodes: nodes.as_mut_slice(), edit words: words.as_mut_slice(), edit staged: staged.as_mut_slice())!=1: return false
"""
        projected=str(bool(root)).lower()
        counter=0
        for mode,op,size,fill,reserved,initial,first,second,step,ticket in rows:
            if mode!=root:
                continue
            assert initial==[0]*len(initial)
            tests+=f"""	if true:
		let offset=ch_prepare_input(projected: {projected}, op: {op}, prefix: 11, base: 12, length: {size}, edit staged: staged.as_mut_slice(), edit dst: buf.as_mut_slice())
		if as_u32(offset!=0)!={reserved}: return false
		if staged[0]!=offset+{len(initial)}: return false
"""
            for i,byte in enumerate(initial):
                tests+=f"\t\tif buf[offset+{i}]!={byte}: return false\n\t\tbuf[offset+{i}]={fill}\n"
            for code in [first,second]:
                counter+=1
                tests+=f"\tif ch_push_input(projected: {projected}, edit q: q.as_mut_slice(), edit nodes: nodes.as_mut_slice(), edit words: words.as_mut_slice(), ticket: {counter}, edit staged: staged.as_mut_slice(), data: buf.as_slice())!={code}: return false\n"
            tests+=f"\tif ch_turn(edit state: state.as_mut_slice(), edit q: q.as_mut_slice(), edit nodes: nodes.as_mut_slice(), edit words: words.as_mut_slice(), value: 0, packet: 0)!={step}: return false\n"
            tests+=f"\tif ch_ticket(state.as_slice())!={ticket}: return false\n"
        tests+="\treturn true\n"
    return tests
