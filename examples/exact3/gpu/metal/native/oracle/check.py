"""Build and compare the native group independently from the device overlay."""
from pathlib import Path
import json
import os
import platform
import re
import shutil
import struct
import subprocess
import sys

work=Path(os.environ["GM_NATIVE"])
laser=os.environ["LASER"]
mode=sys.argv[1] if len(sys.argv)>1 else "check"
assert mode in {"check","verify-seeds","seed","record","build","replay","harvest"}
commands=[]


def call(argv, log, fail=False, **kwargs):
    p=subprocess.run(argv, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, **kwargs)
    (work/log).write_text(p.stdout)
    cmd=" ".join(map(str,argv)).replace(str(work),"$GM_NATIVE").replace(laser,"$LASER")
    commands.append(dict(command=cmd,exit=p.returncode))
    if bool(p.returncode)!=fail:
        print(p.stdout[-3400:], file=sys.stderr)
        raise SystemExit(f"{cmd} exited {p.returncode}")
    return p.stdout


def original(path, name):
    source=(Path(os.environ["RUST_TREE"])/"gpu/metal"/path).read_text()
    start=source.index("pub(crate) fn "+name+"(") if "<" not in name else source.index("pub(crate) fn "+name)
    return source[start:source.index("\n}", start)+2]+"\n"


def harvest():
    snippets = {
        "limits":[("encode","write"),("encode","read"),("compute","read_bytes"),
                  ("compute","private_buffer"),("compute","compute_set_bytes<")],
    }
    snippets["stamp"]=[("compute","attach_compute_timestamps")]
    snippets["sdk"]=[]
    snippets["encoding"]=[]
    snippets["errors"]=[]
    snippets["host"]=[]
    snippets["draw"]=[("encode","draw"),("encode","texture"),("compute","load_clamp_pipeline")]
    snippets["present"]=[("present","on_presented"),("present","record_presented"),
                         ("present","presenting_completion"),("present","session_state")]
    for key, functions in snippets.items():
        source="use super::*;\n"+"".join(original("src/ffi/"+module+".rs",fn) for module,fn in functions)
        if key=="sdk":
            import sdk
            source=sdk.source()
        if key=="encoding":
            text=(Path(os.environ["RUST_TREE"])/"gpu/metal/src/ffi.rs").read_text()
            source+=text[text.index("pub(super) type Cleanup"):text.index("pub(super) fn os_build(")]
        if key=="host":
            text=(Path(os.environ["RUST_TREE"])/"gpu/metal/src/ffi.rs").read_text()
            for start,end in [("pub(super) fn native<","mod compute;"),
                              ("fn swap_claim(","pub(super) fn claim_layer("),
                              ("pub(super) fn error_text(","/// Darwin/POSIX"),
                              ("/// Classification of a failed","/// An `NSError` as a command buffer")]:
                source+=text[text.index(start):text.index(end)]
            source+="pub(super) fn swap(l:&CAMetalLayer,e:Option<&Claim>,r:Option<&Claim>)->bool{swap_claim(l,e,r)}\n"
            source+="pub(super) fn build(status:i32, output:[u8;128],len:usize)->Result<Vec<u8>,String>{\n"
            source+=text[text.index("    if status != 0 {",text.index("pub(super) fn os_build(")):text.index("use std::sync::mpsc;")]
        if key=="present":
            source+="type CompletedHandler=block2::RcBlock<dyn Fn(NonNull<Cmd>)>;\n"
        if key=="errors":
            text=(Path(os.environ["RUST_TREE"])/"gpu/metal/src/ffi.rs").read_text()
            source+=text[text.index("const POSIX_ENOENT"):text.index("/// An error with `code`")]
        (work/f"reference_{key}.rs").write_text(source)
        shutil.copyfile(f"oracle/{key}.rs",work/f"{key}.rs")
        exe=work/key
        opts=["-O","-L",work,"-lstatic=native_host"] if key=="host" else []
        call(["rustc","--edition=2024",*opts,work/f"{key}.rs","-o",exe],key+"-compile.log")
        observed=call([exe],key+".tsv")
        path=Path(f"oracle/{key}.tsv")
        if mode in ("record","harvest"): path.write_text(observed)
        assert observed==path.read_text(),key


def literal(bs):
    return 'b"'+''.join(f'\\x{v:02x}' for v in bs)+'"'


def boolean(n):
    assert n in (0,1)
    return "true" if n else "false"


def limits(tag,x):
    if tag=="span":
        length,start,n,ok,read=x
        return [f"gm_native_span(capacity: {length}, start: {start}, bytes: {n})=={boolean(ok)}",
                f"gm_native_span(capacity: {length}, start: 0, bytes: {n})=={boolean(read)}"]
    if tag=="row":
        length,row,pitch,count,ok,*out=x
        return [f"gm_native_check_rows(capacity: {length}, row: {row}, pitch: {pitch}, count: {count}, ok: {boolean(ok)}, expected: {literal(out)})"]
    if tag=="inline":
        n,ok=x
        return [f"gm_native_inline({n})=={boolean(ok)}"]
    assert tag=="scratch"
    limit,n,succeed,asked,out=x
    args=f"bytes: {n}, limit: {limit}"
    checks=[f"gm_native_scratch({args}, attempted: false, present: false)=={2 if asked else out}"]
    if asked: checks.append(f"gm_native_scratch({args}, attempted: true, present: {boolean(succeed)})=={out}")
    return checks


def encoding(tag,x):
    assert tag=="encoder"
    explicit,recoveries,failures,thrown,first,held,before,total,forgotten=x
    return [f"gm_native_trace_encoder(explicit: {boolean(explicit)}, recoveries: {recoveries}, failures: {failures}, "
            f"thrown: {boolean(thrown)}, first: {first}, held: {boolean(held)}, before: {before}, total: {total}, forgotten: {boolean(forgotten)})"]


def errors(tag,x):
    assert tag=="error" and len(x)%3==1
    data=b"".join(struct.pack("<BBQ",*x[i:i+3]) for i in range(1,len(x),3))
    return [f"gm_native_error_trace(log: {literal(data)}, discard: {boolean(x[0])})"]


def present(tag,x):
    if tag=="handler":
        available,record,out=x
        return [f"gm_native_handler(selector: {boolean(available)}, record: {boolean(record)})=={out}"]
    if tag=="presented":
        status,completed,out=x
        return [f"gm_native_presented(status: {status}, completed: {completed})=={boolean(out)}"]
    assert tag=="session"
    has,asleep,key,read,out=x
    args=f"present: {boolean(has)}, asleep: {boolean(asleep)}"
    calls=[f"gm_native_session({args}, console: 3)=={9 if read else out}"]
    if read: calls.append(f"gm_native_session({args}, console: {key})=={out}")
    return calls


def host(tag,x):
    if tag=="background":
        domain,read,code,denied,out=x
        calls=[f"gm_native_background(metal: {boolean(domain)}, read: false, code: 0, denied: {denied})=={read}"]
        if read: calls.append(f"gm_native_background(metal: true, read: true, code: {code}, denied: {denied})=={out*2}")
        return calls
    if tag=="message":
        kind,n,*data=x
        return [f"gm_native_compare_message(kind: {kind}, text: {literal(data[:n])}, expected: {literal(data[n:])})"]
    if tag=="claim":
        current,expected,replacement,out=x
        return [f"gm_native_claim(current: {current}, expected: {expected})=={boolean(out)}"]
    assert tag=="build"
    failed,n,out,*data=x
    return [f"gm_native_os_build(failed: {boolean(failed)}, count: {n}, buffer: {literal(data)})=={out}"]


def draw(tag,x):
    if tag=="draw":
        indexed,wide,shifted,first,end,start,stop,origin,o,n,m,b=x
        return [f"gm_draw_trace(indexed: {boolean(indexed)}, wide: {boolean(wide)}, shifted: {boolean(shifted)}, "
                f"first: {first}, end: {end}, start: {start}, stop: {stop}, origin: {origin}, offset: {o}, "
                f"count: {n}, instances: {m}, extended: {boolean(b)})"]
    if tag=="texture":
        layers,multi,bits,kind,length,usage=x
        return [f"gm_texture_trace(layers: {layers}, multi: {boolean(multi)}, bits: {bits}, kind: {kind}, length: {length}, usage: {usage})"]
    if tag=="clamped":
        indexed,available,out=x
        return [f"gm_native_clamped(indexed: {boolean(indexed)}, available: {boolean(available)})=={boolean(out)}"]
    assert tag=="clamp"
    fail,calls,out=x
    return [f"gm_clamp_trace(fault: {fail}, calls: {calls}, result: {out})"]


def stamp_case(tag,x):
    assert tag=="stamp" and len(x)==12
    args=", ".join(f"{key}: {value}" for key,value in zip(["start","end",*"abcdefghij"],x))
    return [f"gm_stamp_test({args})"]


def sdk_case(tag,x):
    assert tag=="sdk"
    vendor,osname,abi,env,expected=x
    def token(s): return 'b"'+s.replace("-","")+'"'
    value=literal(bytes.fromhex(expected.replace("-","")))
    return [f"gm_sdk_test(vendor: {token(vendor)}, os: {token(osname)}, abi: {token(abi)}, env: {token(env)}, expected: {value})"]


def generate(focus):
    body,imports,counts=[],[],{}
    for key,fmt in [("limits",limits),("encoding",encoding),("errors",errors),("present",present),("host",host),("draw",draw),("sdk",sdk_case),("stamp",stamp_case)]:
        if focus and focus!=key: continue
        source=Path(f"oracle/{key}_test.lsrk").read_text().splitlines()
        imports.extend(line for line in source if line.startswith("from "))
        body.extend(line for line in source if not line.startswith("from "))
        lines=Path(f"oracle/{key}.tsv").read_text().splitlines()
        for i in range(0,len(lines),12):
            body.extend([f"pub fn test_gm_{key}_case_{i}() -> bool:","\tfacets fuel"])
            for line in lines[i:i+12]:
                tag,*cols=line.split()
                counts[tag]=counts.get(tag,0)+1
                for check in fmt(tag,cols if key=="sdk" else list(map(int,cols))):
                    body.append(f"\tif not ({check}): return false")
            body.append("\treturn true")
    assert counts
    (work/"native_test.lsrk").write_text("\n".join(imports+body)+"\n")
    return counts


def replay(fail=False):
    data=json.loads(call([laser,"test",work/"native_test.lsrk","--json"],"test.log",fail))
    sys.path.insert(0,str(Path("../oracle").resolve()))
    from test_report import completed
    completed(data,work/"native_test.lsrk",negative=fail)
    if fail:
        assert data["failed"]>0
        return data["failed"]
    assert data["ok"] and data["passed"]>0
    return {k:data[k] for k in ["passed","failed","arms"]}


def stamp_wasm():
    call([laser,"build",work/"native_stamp.lsrk","--release","--lean","--target=wasm32",
          "-o",work/"stamp.wasm"],"stamp-wasm-build.log")
    return json.loads(call(["node","oracle/stamp.mjs",work/"stamp.wasm"],"stamp-wasm.log"))


def mutate():
    sys.path.insert(0,str(Path("../oracle").resolve()))
    import seeded

    def prepare(name):
        stem=Path(name).stem.removeprefix("native_")
        generate(stem)
        return work/"native_test.lsrk", [Path("oracle",stem+ext) for ext in [".tsv","_test.lsrk"]]

    edits=[
        ("stamp","packet[7]=start","packet[7]=end"),
        ("stamp","packet[9]=end","packet[9]=start"),
        ("stamp","packet[4]=3","packet[4]=2"),
        ("sdk","vendor.len!=5","vendor.len==5"),
        ("sdk","if catalyst or","if catalyst and"),
        ("sdk","if packet.len>=data.len","if packet.len>data.len"),
        ("draw","instances!=0","instances==0"),
        ("draw","if wide: stride=4","if wide: stride=2"),
        ("draw","if attach or multi","if attach"),
        ("draw","return stage+5","return stage+4"),
        ("host","current==expected","current!=expected"),
        ("host","if not metal: return 0","if not metal: return 1"),
        ("host","if count<2","if count<=2"),
        ("host","output[end+i]","output[end-i]"),
        ("present","if record: return 2","if record: return 1"),
        ("present","status==completed","status!=completed"),
        ("present","bits|3","bits|1"),
        ("errors","answer>=512","answer>512"),
        ("errors","depth==8","depth==7"),
        ("errors","stack[depth+1]=7","stack[depth+1]=6"),
        ("encoding","if state==3: return 5","if state==4: return 5"),
        ("encoding","if state==7: return 6","if state==8: return 6"),
        ("encoding","if event==1: return 4","if event==1: return 3"),
        ("limits","start<=capacity","start<capacity"),
        ("limits","bytes<=4096","bytes<4096"),
        ("limits","slot<8","slot<=8"),
        ("limits","height>capacity/pitch","height>=capacity/pitch"),
        ("limits","job[0]+job[1]","job[0]+job[2]"),
        ("limits","if bytes>limit","if bytes>=limit"),
        ("limits","if not present: return 3","if present: return 3"),
    ]
    labelled=[(f"native_{stem}.lsrk",f"{stem}: {a} -> {b}",a,b) for stem,a,b in edits]
    return seeded.check("native",work,labelled,prepare,replay,mode=="seed")


files=Path("join.txt").read_text().splitlines()
for file in files:
    shutil.copyfile(file,work/file)
if Path("../shared.lsrk").exists():
    shutil.copyfile("../shared.lsrk",work/"shared.lsrk")
if mode in ("verify-seeds","seed"):
    mutate()
    sys.exit()
if mode=="replay":
    generate(os.getenv("GM_NATIVE_FOCUS",""))
    print(replay())
    if os.getenv("GM_NATIVE_FOCUS","") in ("","stamp"):
        print(stamp_wasm())
    sys.exit()
lean={}
for file in files:
    key=Path(file).stem
    output=call([laser,"build",work/file,"--release","--lean","--emit-abi",work/"abi",
                 "--static-lib",work/f"lib{key}.a"],key+".log")
    approved,total=(0,0) if "Lean CheckIr (no sites)" in output else map(int,(re.search(r"LEAN (\d+)/(\d+)",output) or re.search(r"(\d+)/(\d+) CheckIr sites",output)).groups())
    lean[key]=dict(approved=approved,residual=total-approved)
if mode=="build": sys.exit()
harvest()
if mode=="harvest": sys.exit()
generated=json.loads(call([work/"host","generated"], "build-inputs.log"))
print(generated,flush=True)
counts=generate("")
tests=replay()
tests["compute_wasm"]=stamp_wasm()
print(counts,tests,flush=True)
from ownership import check
controls=check(work,laser,call)
faults=mutate()
report=dict(host=[platform.system(),platform.machine()],compiler=os.environ["K_PIN"],exact3=os.environ["EXACT3_PIN"],
            rustc=call(["rustc","--version"],"rustc.log").strip(),commands=commands,rung1=lean,
            rung2=dict(added_adapter_controls=controls,vectors=counts,generated=generated,refused=faults,seeded="verified",**tests))
Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
