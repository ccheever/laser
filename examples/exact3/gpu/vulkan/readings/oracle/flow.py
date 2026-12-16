import controls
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
    if stem=="frames":
        files["provider"] = b'from "processor.lsrk" import gv_processor_spread\n'
    for name,body in files.items():
        (S/name).write_bytes(body)
    unit = S/(stem+"_unit.lsrk")
    src = files.get("provider",b"")+files[stem+".lsrk"]+b"\n"+files["readings.lsrk"]
    unit.write_bytes(src)
    log = run([laser,"build",unit,"--release","--lean","--emit-abi",S/"abi","--static-lib",S/("lib"+stem+".a")],stem+"-lean")
    yes,total = map(int,re.search(r"LEAN (\d+)/(\d+)",log).groups())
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
    prefix = "provider " if "provider" in files else ""
    cmds=faults.commands("cat "+prefix+stem+".lsrk readings.lsrk tests > mutated.lsrk && ")
    if faults.matches(key,old,files,cmds):
        return old
    cache = S/(stem+"-sweep.json")
    if cache.exists():
        record = json.loads(cache.read_text())
        if faults.matches(key,record,files,cmds):
            return record
    result,bad=faults.campaign(key,stem+".lsrk",files,cmds)
    assert not bad,bad
    result["equivalent"] = []
    cache.write_text(json.dumps(result,indent=2)+"\n")
    return result

def cache(old):
    files,src,lean = build("cache",[Path("../shared/saved_cache.lsrk"),Path("../shared.lsrk")])
    ws = S/"gpu"
    crate = ws/"vulkan"
    # Use the reference implementation verbatim apart from boundary imports.
    original = (rust/"gpu/vulkan/examples/reading/private.rs").read_text()
    body = original[original.index("use rustix"):].replace("use std::{fs::File, os::fd::OwnedFd, path::Path};","")
    (crate/"tests/stock.in").write_text(body)
    (crate/"tests/unix_reference.rs").write_text(original)
    shutil.copyfile("oracle/adapter/private.rs",crate/"examples/reading/private.rs")
    tests = (rust/"gpu/vulkan/tests/reading.rs").read_text()
    head = '#[path="unix_reference.rs"] mod reference;\nmod k {include!(env!("CACHE_ABI"));}\n'
    (crate/"tests/cache.rs").write_text(head+tests[tests.index("#[path = "):]+Path("oracle/cache.rs").read_text())
    entries = controls.instrument(S/"abi/cache_unit.rs",[Path("oracle/adapter/private.rs")],"gv_")
    path = S/"cache.jsonl"
    path.unlink(missing_ok=True)
    log = run(["cargo","rustc","--offline","--locked","--release","--manifest-path",ws/"Cargo.toml","-p","exact-gpu-vulkan","--test","cache","--message-format=json","--",f"-Lnative={S}","-lstatic=cache"],"cache-build",
              env={"CACHE_ABI":str(S/"abi/traced.rs"),"CACHE_LOG":str(path)})
    exe, = [m["executable"] for m in map(json.loads,log.splitlines()) if m.get("executable") and m["target"]["name"]=="cache"]
    log,control = controls.compare(exe,"cache-host",entries)
    assert not control["unreached"]
    original = re.findall(r"#\[test\]\s*fn (\w+)",tests)
    extra = re.findall(r"#\[test\]\s*fn (\w+)",Path("oracle/cache.rs").read_text())
    assert original and sorted(original+["cache_path_errors"])==control["cases"]
    assert sorted(original+extra)==sorted(re.findall(r"^test (\w+) \.\.\. ok$",log,re.M))
    assert "0 failed" in log and "test cache_traces ... ok" in log
    rows = list(dict.fromkeys(path.read_bytes().splitlines()))
    saved = Path("oracle/cache.jsonl")
    data = b"\n".join(rows)+b"\n"
    assert data==saved.read_bytes()
    code = Path("oracle/cache_tests.lsrk").read_text()
    for i,line in enumerate(rows):
        kind,name,fd,msg,trace = json.loads(line)
        events = b"".join(struct.pack("<7Q",*e) for e in trace)
        lit = vectors.literal
        code += f'''\npub fn test_gv_readings_cache_{i}() -> bool:
\treturn gv_readings_trace(kind:{kind},name:{lit(name.encode())},events:{lit(events)},fd:{fd},text:{lit(msg.encode())})
'''
    result = dict(lean=lean,original_tests=len(original),additional=extra,controls=control,traces=len(rows),**replay("cache",files,src,code.encode()))
    if g.mode!="test": result["mutations"]=sweep("cache",files,old.get("mutations"))
    return result

def launches(old):
    files,src,lean = build("launch",[Path("../shared.lsrk"),Path("../shared/compile_turn.lsrk"),Path("../shared/saved_cache.lsrk")])
    ex = rust/"gpu/vulkan/examples"
    runner = (ex/"reading/run.rs").read_text()
    def span(a,b):
        return runner[runner.index(a):runner.index(b,runner.index(a))]
    code = span("const MAX_LOAD","fn load()")+span("fn start_load","fn triple(")
    code += span("fn check_temperature","/// The frames of a measured block")
    code += span("fn spans(","/// One command buffer, submission")
    code = code.replace("std::process::exit(","exit(").replace("std::thread::sleep(","sleep(")
    matched = (ex/"matched_vulkan.rs").read_text()
    code += matched[matched.index("fn main()"):matched.index("#[cfg(not")].replace("fn main()","fn matched()").replace("std::fs::read","fs::read").replace("exact_gpu_vulkan::","")
    (S/"runner.in").write_text(code)
    shutil.copyfile("oracle/launch.rs",S/"launch.rs")
    run(["rustc","--edition=2024","-Awarnings","-O",S/"launch.rs","-o",S/"launch"],"launch-build")
    log = run([S/"launch","fixture"],"launch-emit")
    data = list(dict.fromkeys(log.splitlines()))
    saved = Path("oracle/launch.jsonl")
    assert data==saved.read_text().splitlines()
    code = Path("oracle/launch_tests.lsrk").read_text()
    paths = []
    for i,directory in enumerate(["",".","/","./","fixtures","fixtures/","a//b","café","x/../y"]):
        output = run([S/"launch",directory],"quad-"+str(i),env={"QUAD_PATH":"1"})
        paths.append([directory,*map(json.loads,output.splitlines())])
    saved = Path("oracle/paths.json")
    assert json.loads(saved.read_text())==paths
    for i,(directory,manifest,quad) in enumerate(paths):
        path = vectors.literal(directory.encode())
        for op,expected in [(3618,manifest),(3645,quad)]:
            code += f'\npub fn test_gv_readings_quad_{i}_{op}() -> bool:\n\treturn gv_readings_quad_case(path:{path},expected:{vectors.literal(bytes(expected))},op:{op})\n'
    entry = (ex/"reading.rs").read_text().replace('target_os =','reading_os =')
    (S/"reading.rs").write_text(entry)
    (S/"reading").mkdir(exist_ok=True)
    (S/"reading/run.rs").write_text('pub fn run(){println!("run");}')
    for tag,platform in enumerate(["macos","linux","android","windows"]):
        run(["rustc","--edition=2024","--cfg",f'reading_os="{platform}"',S/"reading.rs","-o",S/"entry"],"entry-"+platform)
        stdout = run([S/"entry"],"dispatch-"+platform)
        assert stdout in ("run\n","")
        code += f'\npub fn test_gv_readings_entry_{tag}() -> bool:\n\treturn gv_readings_entry({tag})=={str(bool(stdout)).lower()}\n'
    for i,line in enumerate(data):
        mode,process,status,events = json.loads(line)
        trace = vectors.literal(b"".join(struct.pack("<QQ",*e) for e in events))
        code += f'''\npub fn test_gv_readings_launch_{i}() -> bool:
\treturn gv_readings_launch_trace(mode:{mode},process:{process},code:{status},trace:{trace})
'''
    result = dict(lean=lean,traces=len(data),**replay("launch",files,src,code.encode()))
    if g.mode!="test": result["mutations"]=sweep("launch",files,old.get("mutations"))
    return result

def normalized(data):
    import math
    rows = list(map(json.loads,data.splitlines()))
    for _,kind,_,_,values in rows:
        if kind!=2:
            for i,bits in enumerate(values):
                if math.isnan(struct.unpack("<d",struct.pack("<Q",bits))[0]):
                    values[i] = "NaN"
    return rows

def frames(old):
    files,src,lean = build("frames",[Path("../shared.lsrk"),Path("../processor/processor.lsrk"),Path("../shared/processor_sample.lsrk"),Path("../shared/processor_record.lsrk")])
    runner = (rust/"gpu/vulkan/examples/reading/run.rs").read_text()
    code = runner[runner.index("const FRAMES:"):runner.index("/// The clock reads")]
    code += runner[runner.index("fn sampling("):runner.index("/// What a launch is read")]
    (S/"sets.in").write_text(code.replace("std::thread::sleep(","sleep("))
    blocks = (rust/"gpu/measurements/frame_blocks.rs").read_text()
    (S/"spread.in").write_text(blocks[blocks.index("pub(super) fn spread"):blocks.index("pub(super) fn first")])
    shutil.copyfile("oracle/frames.rs",S/"sets.rs")
    run(["rustc","--edition=2024","-Awarnings","-O",S/"sets.rs","-o",S/"sets"],"sets-build")
    data = run([S/"sets"],"sets-emit")
    saved = Path("oracle/sets.jsonl")
    assert normalized(data)==normalized(saved.read_text())
    code = Path("oracle/set_tests.lsrk").read_text()
    for i,line in enumerate(saved.read_text().splitlines()):
        process,kind,status,events,expected = json.loads(line)
        trace = vectors.literal(b"".join(struct.pack("<7Q",*e) for e in events))
        answer = vectors.literal(struct.pack("<"+"Q"*len(expected),*expected))
        code += f'''\npub fn test_gv_readings_set_{i}() -> bool:
\treturn gv_readings_set_trace(process:{process},kind:{kind},code:{status},events:{trace},answer:{answer})
'''
    result = dict(lean=lean,traces=len(data.splitlines()),**replay("frames",files,src,code.encode()))
    if g.mode!="test": result["mutations"]=sweep("frames",files,old.get("mutations"))
    return result

def attempts(old):
    files,src,lean = build("attempt",[Path("../shared.lsrk")])
    runner = (rust/"gpu/vulkan/examples/reading/run.rs").read_text()
    code = runner[runner.index("fn counts("):].replace("std::env::args()","args()").replace("std::process::exit(","exit(")
    (S/"attempt.in").write_text(code)
    shutil.copyfile("oracle/attempt.rs",S/"attempt.rs")
    rows = []
    for checked,setting in enumerate(["no","yes"]):
        run(["rustc","--edition=2024","-Awarnings","-Cdebug-assertions=yes",
             "-Coverflow-checks="+setting,"-O",S/"attempt.rs","-o",S/"attempt"],"attempt-build-"+setting)
        data = run([S/"attempt"],"attempt-emit-"+setting)
        assert data==Path("oracle/attempt-"+setting+".jsonl").read_text()
        rows.extend((checked,line) for line in data.splitlines())
    code = Path("oracle/attempt_tests.lsrk").read_text()
    for i,(checked,line) in enumerate(rows):
        mode,process,name,frames,status,events = json.loads(line)
        trace = vectors.literal(b"".join(struct.pack("<5Q",*e) for e in events))
        tag = ["","draw","empty","upload","readback","shared","other"].index(name)
        code += f'''\npub fn test_gv_readings_attempt_{i}() -> bool:
\tif {tag}!=0 and gv_readings_filter(b"{name}")!={tag}: return false
\treturn gv_readings_attempt_trace(mode:{mode},process:{process},kind:{tag},frames:{frames},code:{status},checked:{checked},events:{trace})
'''
    result = dict(lean=lean,traces=len(rows),**replay("attempt",files,src,code.encode()))
    if g.mode!="test": result["mutations"]=sweep("attempt",files,old.get("mutations"))
    return result
