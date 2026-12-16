import struct
from pathlib import Path


def literal(data):
    return 'b"' + ''.join('\\x%02x' % x for x in data) + '"'


def harvest(d, run, rustc, host, env, root):
    fixture = d/"queue_cases.rs"
    fixture.write_text((root/"store/collection-host/tests/queue.rs").read_text().replace("exact_collection_host::queue", "crate::observed"))
    env["QUEUE_CASES"] = str(fixture)
    env["QUEUE_SOURCE"]=str(root/"store/collection-host/src/queue.rs")
    env["TRACE"] = str(d/"trace")
    run(*rustc, "--test", "oracle/trace.rs", "--cfg", 'target_arch="wasm32"', "-Aexplicit_builtin_cfgs_in_flags", "-o", d/"trace_test")
    log = run(d/"trace_test","--test-threads=1")
    assert "13 passed" in log
    vectors=[]
    for row in (d/"trace").read_text().splitlines():
        if row=="new":
            vectors.append([])
            continue
        fields = row.split()
        op = int(fields[0])
        events = vectors[-1]
        if op==20:
            a,b,c,n=map(int,fields[1:5])
            if events and not n and events[-1][0:2]==[20,a] and events[-1][3:5]==[c,0] and events[-1][2]+events[-1][5]==b:
                events[-1][5]+=1
            else:
                events.append([op,a,b,c,n,1,fields[5] if n else ''])
        else:
            events.append(list(map(int,fields))+([0] if len(fields)==5 else []))
    return vectors


def queue_test(code,vectors):
    body = code + Path('oracle/replay.lsrk').read_text()
    for i, events in enumerate(vectors):
        buf = b"".join(struct.pack("<6I",*e[:6])+ (bytes.fromhex(e[6]) if e[0]==20 else b"") for e in events)
        body += f"\npub fn test_ch_trace_{i}() -> u32:\n\tfacets no_gc, fuel\n\treturn ch_replay({literal(buf)})\n"
    return body


def check_queue(d, run, rustc, host, env, root, libs, laser, verify):
    vectors=harvest(d,run,rustc,host,env,root)
    import json
    assert vectors==json.loads(Path("oracle/traces.json").read_text())
    code="".join(Path(f+".lsrk").read_text() for f in ["types","price","native_store","queue"])
    src=d/"queue.lsrk"
    src.write_text(code+Path("owner.lsrk").read_text())
    proof=verify(src)
    run(laser,"build",src,"--release","--lean","--owner","ChQueue","--emit-abi",d/"q","--static-lib",d/"libq.a")
    env["K_QUEUE"]=str(d/"q/queue.rs")
    src=d/"replay.lsrk"
    src.write_text(queue_test(code,vectors))
    print(run(laser,"test",src),flush=True)
    seeds=[
        ("s.debt!=0 and not s.closing","s.debt!=0",-1),
        ("if value==3 and not s.holds and not s.stopped and not s.closing:", "if value==3 and not s.holds and not s.stopped:",-1),
        ("debt==1 or (retries and s.paid==0)","debt==1 or retries",19),
        ("if value==1: s.run=0","if value!=0: s.run=0",21),
        ("ch_words(words)>=limit","ch_words(words)>limit",0),
        ("s.closing or not waiting or s.run<8","false",7),
        ("s.paid!=0","s.paid==4294967295",5),
        ("CH_LIGHT: u64=4096","CH_LIGHT: u64=4097",6),
        ("if ch_count(nodes:, lane: CH_BARRIER)!=0","if false",0),
        ("phase==8 and value==1","phase==8 and value==0",3),
        ("s.run==8","s.run==9",17),
        ("if ch_count(nodes:, lane: CH_READ)!=0","if ch_count(nodes:, lane: CH_APPLY)==0 and ch_count(nodes:, lane: CH_READ)!=0",7),
        ("s.closing or not waiting or s.run<8","s.closing",8),
        ("s.barrier=2","s.barrier=1",4),
        ("s.stopped=value==0","s.stopped=false",11),
        ("s.stopped=value==1","s.stopped=false",11),
        ("s.settling=true","s.settling=false",12),
        ("s.held=s.ticket","s.held=0",17),
        ("bits=bits>>8","bits=bits>>7",11),
        ("if i==CH_BARRIER: continue","if i==CH_READ: continue",0),
        ("s.closing=true","s.closing=false",0),
        ("4294967296|as_u64(s.held)","as_u64(s.held)",0),
        ("if phase==5: return 14","if phase==5: return 0",0),
        ("s.paid=ch_count(nodes:, lane: CH_RETRY)","s.paid=0",0),
        ("if dst.len!=item.length","if dst.len<item.length",0),
    ]
    for old,new,i in seeds:
        assert code.count(old)==1,old
        src.write_text(queue_test(code.replace(old,new),[vectors[i]]))
        print("testing",old,flush=True)
        err=run(laser,"test",src,reject=True)
        if "FAIL test_ch_" not in err:
            raise ValueError((old,err[-600:]))
        print("rejected",old,flush=True)
    run(*rustc,"--crate-name","adapted","--crate-type","rlib",*host,"-L",d,"-lstatic=q","oracle/adapter/lib.rs","-o",d/"libadapted.rlib")
    run(*rustc,"--test",root/"store/collection-host/tests/queue.rs","--extern","exact_collection_host="+str(d/"libadapted.rlib"),
        "-L","dependency="+str(libs["exact_collection_host"].parent),"-o",d/"aq")
    log=run(d/"aq")
    assert "10 passed" in log
    return proof,dict(traces=len(vectors), steps=sum(e[0]<4 for v in vectors for e in v),
                      commands=sum(4<=e[0]<=10 for v in vectors for e in v),mutations_rejected=len(seeds))
