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
    code=worker_code()
    src=d/"worker.lsrk"
    src.write_text(code)
    proof=verify(src)
    tests=worker_tests(raw)
    n=replay("worker",code+"\n"+tests,[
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
    return proof,dict(rows=len(raw.splitlines()),details=len(details.splitlines()),mutations_rejected=n,wasm=counts)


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
    return tests+Path("oracle/edges_worker.lsrk").read_text()
