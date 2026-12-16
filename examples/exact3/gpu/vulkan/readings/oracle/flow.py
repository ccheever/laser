import json
import os
from pathlib import Path
import re
import shutil
import struct
import group as g
import fault_run as faults
from group import S, run, laser, rust
from judge import vectors

def build(stem, siblings):
    files = {p.name:p.read_bytes() for p in siblings}
    files[stem+".lsrk"] = Path(stem+".lsrk").read_bytes()
    files["readings.lsrk"] = Path("readings.lsrk").read_bytes()
    for name,body in files.items():
        (S/name).write_bytes(body)
    unit = S/(stem+"_unit.lsrk")
    src = files[stem+".lsrk"]+b"\n"+files["readings.lsrk"]
    unit.write_bytes(src)
    log = run([laser,"build",unit,"--release","--lean","--emit-abi",S/"abi","--static-lib",S/("lib"+stem+".a")],stem+"-lean")
    yes,total = map(int,re.search(r"(\d+)/(\d+)",log).groups())
    abi = S/"abi"/(unit.stem+".rs")
    pin = re.search(r"laserc \(git (\w+)\)",abi.read_text())[1]
    assert os.environ["K_PIN"].startswith(pin)
    return files, src, dict(approved=yes,total=total,residual=total-yes,compiler=pin,sha256=faults.digest(src))

def replay(stem,files,src,tests):
    args = [laser,"test",S/(stem+"_tests.lsrk"),"--json"]
    args[2].write_bytes(src+b"\n"+tests)
    stats = json.loads(run(args,stem+"-replay"))
    assert stats["passed"]==tests.count(b"pub fn test_")
    files["tests"] = faults.test_exports(tests)
    files["wasm.cjs"] = Path("../oracle/wasm.cjs").read_bytes()
    wasm = S/(stem+"_tests.wasm")
    args[2].write_bytes(src+b"\n"+files["tests"])
    run([laser,"build",args[2],"--target=wasm32","--release","--lean","-o",wasm],stem+"-wasm")
    assert int(run(["node","../oracle/wasm.cjs",wasm],stem+"-node"))==stats["passed"]
    return dict(tests=stats["passed"],arms=stats["arms"]+["wasm32"])

def sweep(stem,files,old):
    key="readings/"+stem
    cmds=faults.commands("cat "+stem+".lsrk readings.lsrk tests > mutated.lsrk && ")
    if faults.matches(key,old,files,cmds):
        return old
    result,bad=faults.campaign(key,stem+".lsrk",files,cmds)
    assert not bad,bad
    return dict(**result,equivalent=[])

def cache(old):
    files,src,lean = build("cache",[Path("../shared/saved_cache.lsrk"),Path("../shared.lsrk")])
    ws = S/"gpu"
    crate = ws/"vulkan"
    # Use the reference implementation verbatim apart from boundary imports.
    original = (rust/"gpu/vulkan/examples/reading/private.rs").read_text()
    body = original[original.index("use rustix"):].replace("use std::{fs::File, os::fd::OwnedFd, path::Path};","")
    (crate/"tests/stock.in").write_text(body)
    shutil.copyfile("oracle/adapter/private.rs",crate/"examples/reading/private.rs")
    tests = (rust/"gpu/vulkan/tests/reading.rs").read_text()
    head = 'mod k {include!(env!("CACHE_ABI"));}\n'
    (crate/"tests/cache.rs").write_text(head+tests[tests.index("#[path = "):]+Path("oracle/cache.rs").read_text())
    path = S/"cache.jsonl"
    log = run(["cargo","rustc","--offline","--locked","--release","--manifest-path",ws/"Cargo.toml","-p","exact-gpu-vulkan","--test","cache","--message-format=json","--",f"-Lnative={S}","-lstatic=cache"],"cache-build",
              env={"CACHE_ABI":str(S/"abi/cache_unit.rs"),"CACHE_LOG":str(path)})
    exe, = [m["executable"] for m in map(json.loads,log.splitlines()) if m.get("executable") and m["target"]["name"]=="cache"]
    assert "3 passed; 0 failed" in run([exe,"--test-threads=1"],"cache-host")
    rows = list(dict.fromkeys(path.read_bytes().splitlines()))
    saved = Path("oracle/cache.jsonl")
    data = b"\n".join(rows)+b"\n"
    if g.mode=="record": saved.write_bytes(data)
    assert data==saved.read_bytes()
    code = Path("oracle/cache_tests.lsrk").read_text()
    for i,line in enumerate(rows):
        kind,name,fd,msg,trace = json.loads(line)
        events = b"".join(struct.pack("<7Q",*e) for e in trace)
        lit = vectors.literal
        code += f'''\npub fn test_gv_readings_cache_{i}() -> bool:
\treturn gv_readings_trace(kind:{kind},name:{lit(name.encode())},events:{lit(events)},fd:{fd},text:{lit(msg.encode())})
'''
    result = dict(lean=lean,original_tests=2,traces=len(rows),**replay("cache",files,src,code.encode()))
    if g.mode!="test": result["mutations"]=sweep("cache",files,old.get("mutations"))
    return result
