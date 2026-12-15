import hashlib
import json
import lzma
import platform
import re
import sys
from pathlib import Path
from collections import Counter
sys.path.extend(["oracle","geometry/oracle"])
from run import binding, commands, compiler_pin, laser, owner, run, suite, tmp, workspace
from harvest import harvest, unpack, here
from vectors import chunks, source
from replay import execute,generate
from groups import combined

def vectors(data,write=False):
    rows,counts=unpack(data)
    packets=list(chunks(rows))
    raw=b"".join(len(p).to_bytes(4,"little")+p for p in packets)
    vector=here/"stock.bin.xz"
    if write:vector.write_bytes(lzma.compress(raw))
    assert lzma.decompress(vector.read_bytes())==raw
    print(len(rows),len(counts),len(packets),flush=True)
    return packets,dict(distinct=len(rows),observed=sum(counts.values()),by_case=counts,sha256=hashlib.sha256(raw).hexdigest())

def packets():
    raw=lzma.decompress((here/"stock.bin.xz").read_bytes())
    i=0
    while i<len(raw):
        n=int.from_bytes(raw[i:i+4],"little")
        i+=4
        yield raw[i:i+n]
        i+=n
    assert i==len(raw)

def replay(data):
    tests=[]
    for i,x in enumerate(data):
        tests.append(generate(x,len(x),"lb_flow_check").replace('test_lb_g_0','test_lb_g_'+str(i)))
    return execute("flow-replay",source()+"".join(tests),len(tests)+1)

def check():
    from mutation import wasm, negative
    from integrate import skipped,feature_cases
    target=Path("flow/evidence.json")
    target.unlink(missing_ok=True)
    pin=compiler_pin()
    info=dict(compiler_pin=pin,exact3_pin="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
              rustc=run("rustc","--version").decode().strip(),host=platform.platform())
    counts,data=harvest()
    batches,fixture=vectors(data)
    del data
    fixture["recorded_suite"]=counts
    fixture["three_arms"]=replay(batches)
    for tag in ["release","forced"]:
        fixture[tag]=wasm(source(),tag,tag=="forced")
        assert fixture[tag]["batches"]==len(batches)
    fixture["mutations"]=negative()
    owner.mkdir(exist_ok=True)
    built=combined()
    info["rung1"]=dict(lean=built["lean_ir"],production=built["production"],sha256=built["sha256"])
    info["rung2"]=fixture
    link=binding(combined=True)
    path=workspace("parity")/"layout/block/src/flow.rs"
    code=path.read_text()
    needle="lb_native::lb_flow_alignment(&row).unwrap()"
    assert code.count(needle)==1
    path.write_text(code.replace(needle,'eprintln!("lb-flow alignment");'+needle))
    integrated={}
    for name in ("block","parity"):
        stats,log=suite("parity",name,link)
        stats["alignment_calls"]=log.count(b"lb-flow alignment")
        assert stats["alignment_calls"]>0,(name,stats)
        integrated[name]=stats
    assert integrated["block"]["passed"]+Path("flow/oracle/extra.rs").read_text().count("#[test]")==counts["passed"]
    assert integrated["block"]["ignored"]==counts["ignored"]
    integrated["cases"]=feature_cases(link)
    assert integrated["cases"].keys()<=fixture["by_case"].keys()
    integrated["bypasses"]=skipped(link)
    info["rung3"]=integrated
    info["commands"]=commands
    assert compiler_pin()==pin
    target.write_text(json.dumps(info,indent=2,sort_keys=True)+"\n")
    print("Wrote",target)

if __name__=="__main__":
    if sys.argv[1]=="replay": replay(list(packets()))
    elif sys.argv[1]=="check":check()
    elif sys.argv[1]=="capture": vectors(harvest()[1],True)
    else:raise SystemExit("expected replay, capture or check")
