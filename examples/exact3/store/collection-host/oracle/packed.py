import json
from pathlib import Path
from publication import packed_queue


def packed(d,run,laser,verify,replay):
    code=packed_queue()
    src=d/"packed.lsrk"
    src.write_text(code)
    proof=verify(src)
    module=d/"packed.wasm"
    run(laser,"build",src,"--target=wasm32","--lean","--release","-o",module)
    trace=json.loads(run("node","oracle/packed.mjs",module))
    assert trace==dict(traces=19,steps=633,commands=1423,requests=9365)
    trace["mutations_rejected"]=replay("portable_queue",code+Path("oracle/packed.lsrk").read_text(),[
        ("words[p]=word.bits","words[p]=0"),
        ("q[7]=as_u64(s.holds)","q[7]=0"),
        ("q[5]=s.packet","q[5]=0"),
        ("q[4]=as_u64(s.ticket)","q[4]=0"),
        ("let p=1+4*i\n\tnodes[p]=node.ticket","let p=1+4*i\n\tnodes[p]=0"),
        ("if i>=(words.len-1)/2","if i+1>=(words.len-1)/2"),
        ("if i>=(nodes.len-1)/4","if i+1>=(nodes.len-1)/4"),
    ])
    return proof,trace
