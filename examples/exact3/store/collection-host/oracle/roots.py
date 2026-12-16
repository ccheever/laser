import json
import os
from pathlib import Path
from publication import linked
from opened import payload_tests
from runenv import parity


def roots(d,run,laser,verify,replay):
    proof={}
    release=Path(os.environ["CARGO_TARGET_DIR"])/"wasm32-unknown-unknown/release"
    opened=run("node","oracle/opened.mjs","--record",release)
    assert opened==Path("oracle/opened.jsonl").read_text()
    stats=dict(tests=0,mutations_rejected=0,opened_vectors=len(opened.splitlines()))
    for name in ["canonical","slab"]:
        projected=name=="slab"
        code=linked(name)
        src=d/(name+".lsrk")
        src.write_text(code)
        proof[name]=verify(src)
        test=Path("oracle/link.lsrk").read_text().replace("EXPECTED_ROOT",str(projected).lower())
        test=test.replace("EXPECTED_WIDTH","9" if projected else "1").replace("EXPECTED_CANCEL","23" if projected else "62")
        root=("return ch_slab()","return false") if projected else ('return ch_projected(b"exact_collection_host")','return true')
        test+=payload_tests(projected)
        seeds=[root]
        if not projected:
            seeds+=[("args[2]=q[5]","args[2]=raw[4]"),
                    ("args[2]=state[CH_GRANT]","args[2]=raw[3]"),
                    ("if op>=CH_OPEN_VIEW: return ch_view","if op>CH_OPEN_VIEW: return ch_view"),
                    ("if size==0 or dst.len<size","if size==0 or dst.len==0"),
                    ("bank[dst+i]=data[i]","bank[dst+i]=0"),
                    ("if receipt: other=20","if receipt: other=16"),
                    ("if as_u64(data.len)>cap-a.size-b.size","if as_u64(data.len)>=cap-a.size-b.size"),
                    ("if status==CH_SPACE: return status","if status==CH_SPACE: return 0")]
        else:
            seeds+=[("lease: pending[1], data: tmp.take(length)","lease: prior, data: tmp.take(length)")]
        stats["mutations_rejected"]+=replay(name+"_test",code+test,seeds)
        stats["tests"]+=parity[name+"_test"]
        module=d/(name+".wasm")
        run(laser,"build",src,"--target=wasm32","--release","--lean","-o",module)
        stats[name]=json.loads(run("node","oracle/linked.mjs",module,int(projected)))
        assert stats[name]["rows"]==32
    return proof,stats
