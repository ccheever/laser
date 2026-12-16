"""Compare the K provider with requests from unmodified Rust case inputs."""
from collections import Counter
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys

here=Path(__file__).resolve().parent
group=here.parent
root=group.parent
sys.path.insert(0,str(root/'oracle'))
import compiler_guard
import native_report
from projections import selected
import harvest

work=Path(os.environ["AT_WORK"]).resolve()
env=dict(os.environ)
if env.get("AT_SDKROOT"):
    env["SDKROOT"]=env["AT_SDKROOT"]


def source():
    def take(path,names):
        return selected((root/"devices"/path).read_text(),names)
    return "\n".join([
        take("vendor/base/text.lsrk","base_find base_scalar base_validate"),
        take("common.lsrk","at_devices_bad at_devices_put"),
        take("commands.lsrk","at_devices_args at_devices_arg at_simulator_launch at_simulator_install"),
        *((group/name).read_text() for name in (group/"order").read_text().splitlines())])


def run(*args):
    subprocess.run(args,cwd=work,env=env,check=True)


def library():
    (work/"dialogs.lsrk").write_text(source())
    run(env["LASER"],"build","dialogs.lsrk","--release","--lean","--static-lib","libdialogs.a","--emit-abi","abi")



def pack(words):
    return b"".join(x.encode()+b"\0" for x in words)


def vectors(text):
    rows=iter(row.split("\t") for row in text.splitlines())
    for kind,*data in rows:
        if kind=="build":
            directory,tag,module,count,*rest=data
            n=int(count)
            assert n or not rest[0]
            params=dict(dir=directory,tag=tag,module=module)
            op,*expected=next(rows)
            assert op=="compile"
            yield "swift",dict(sdk="@SDK",root="@ROOT",**params,defines=pack(rest[:n]),files=pack(rest[max(n,1):])),pack(expected)
            if module:
                op,*expected=next(rows)
                assert op=="sign"
                yield "sign",params,pack(expected)
        elif kind=="request":
            id_,docs,identifier,report,only=data
            assert not only or only.startswith("--only=")
            op,*expected=next(rows)
            assert op=="launch"
            yield "launch",dict(id=id_,docs=docs,identifier=identifier,report=report,only=only.removeprefix("--only=")),pack(expected)
        else:
            assert kind=="spawn" and data[:2]==["simctl","spawn"]
            yield "spawn",dict(id=data[2],binary=data[3]),pack(data)


def validation():
    yield "launch",dict(id="id",docs="A B/",identifier="π",report="🎨",only=""),pack(["simctl","launch","--stderr=A B/🎨.stderr","id","π"])
    for name,params in (
        ("launch",dict(id="id",docs="d",identifier="b",report="t",only="x")),
        ("sign",dict(dir="d",tag="tag",module="m")),
        ("spawn",dict(id="i",binary="bin")),
        ("swift",dict(sdk="s",root="r",dir="d",tag="t",module="m",defines=b"D\0",files=b"f\0")),
    ):
        for field in params:
            if field=="root": continue
            for bad in (b"x\0x",b"\xff",b""):
                if bad==b"" and field in ("only","defines"):continue
                yield name,dict(params,**{field:bad}),None
    for bad in (b"",b"\0",b"x",b"\xff\0",b"x\0\0"):
        yield "swift",dict(sdk="s",root="r",dir="d",tag="t",module="",defines=b"",files=bad),None
    yield "swift",dict(sdk="s",root="",dir="d",tag="t",module="",defines=b"",files=b"x\0"),None



def access_vectors(text):
    rows=[line.split("\t") for line in text.splitlines()]
    assert len(rows)==14
    for i,(op,*args) in enumerate(rows):
        slot=i if i<6 else i-7 if 7<=i<=12 else None
        assert op==("build" if i<6 else "xcodebuild" if i in (6,13) else "install")
        bundle=""
        if op=="install":
            _,app,dev,_=rows[slot]
            bundle=f"@BUNDLE-{app}-{dev}"
            assert args==["simctl","install","DIALOG-UDID",bundle]
        yield "access",dict(step=i,root=".",id="DIALOG-UDID",bundle=bundle),pack(args)


def access_limits():
    for step in (14,4294967295):
        yield "access",dict(step=step,root=".",id="d",bundle="b"),None
    for step in range(14):
        for key in (["root"] if step<=6 else ["id","bundle"] if step<13 else ["root","id"]):
            for bad in (b"",b"x\0"):
                fields=dict(step=step,root=".",id="d",bundle="b")
                fields[key]=bad
                yield "access",fields,None


def cursor():
    return """
pub fn test_at_dialog_cursor() -> bool:
	for i in 0..<14:
		if at_dialog_next(step: i, ok: false)!=at_devices_bad: return false
		let slot=at_dialog_slot(i)
		if i<6 and slot!=i: return false
		if (i==6 or i==13) and slot!=at_devices_bad: return false
		if i>6 and i<13 and slot!=i-7: return false
		let next=at_dialog_next(step: i, ok: true)
		if i<13 and next!=i+1: return false
		if i==13 and next!=at_devices_bad: return false
	return at_dialog_slot(14)==at_devices_bad and at_dialog_next(step: 14, ok: true)==at_devices_bad
"""

def literal(v):
    if isinstance(v,int): return str(v)
    s=v.encode() if isinstance(v,str) else v
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else f"\\x{b:02x}" for b in s)+'"'


def test(index,name,args,want):
    decl=[f"pub fn test_at_dialog_{name}_{index}() -> bool:","\tfacets fuel"]
    fields=[k+": "+literal(v) for k,v in args.items()]
    if name=="launch":
        decl.append("\tvar scratch: FixedArray[u8,256]=fixed_new()")
        fields.append("edit scratch: scratch.as_mut_slice()")
    size=len(want) if want else 512
    decl.append(f"\tvar dst: FixedArray[u8,{size+1}]=fixed_new()")
    call="at_dialog_"+name+"("+", ".join(fields)+", edit d: dst.as_mut_slice().take_mut("
    if want is None:
        decl.append(f"\treturn {call}{size}))==at_devices_bad")
    else:
        decl.extend([f"\tdst[{size}]=222",f"\tif {call}{size-1}))!=at_devices_bad: return false",
                     f"\tif {call}{size}))!={size}: return false",
                     f"\treturn dst[{size}]==222 and dst.as_slice().eq_at(0,{literal(want)})"])
    return "\n".join(decl)+"\n"


def render(cases):
    return "\n".join(test(i,*row) for i,row in enumerate(cases))+cursor()


def replay(cases):
    tests=render(cases)
    (work/"suite.lsrk").write_text(source()+"\n"+tests)
    native_report.run(work,env,"suite.lsrk",len(cases)+1)
    (work/"wasm.lsrk").write_text(source()+"\n"+tests.replace("pub fn test_at_", "@export_abi\npub fn test_at_"))
    run(env["LASER"],"build","wasm.lsrk","--release","--lean","--target=wasm32","-o","suite.wasm")
    run("node",root/"oracle/wasm.js","suite.wasm",str(len(cases)+1))


def consumer(cases):
    # The consumer sees only the inputs. Compare every returned byte before
    # running the Swift compiler on any request.
    calls=[]
    for name,args,want in cases:
        fields=[literal(value) for value in args.values()]
        if name=="launch":fields.append("&mut scratch")
        fields.append("&mut dst")
        calls.append(f'    let n=at_dialog_{name}({", ".join(fields)}).unwrap();\n    write(&dst[..n as usize]);')
    start="""#[path="abi/dialogs.rs"] mod dialogs;
use dialogs::*;
fn write(bytes:&[u8]){
    use std::io::Write;
    assert_eq!(bytes.last(),Some(&0));
    std::io::stdout().write_all(bytes).unwrap();
}
fn main(){
    let mut dst=[0u8;8192];
    let mut scratch=[0u8;1024];
"""
    (work/"host.rs").write_text(start+"\n".join(calls)+"\n}\n")
    run("rustc","--edition=2021","host.rs","-L",".","-lstatic=dialogs","-o","host")
    actual=subprocess.check_output([work/"host"],cwd=work)
    assert actual==b"".join(want for _,_,want in cases)
    at=0
    commands=[]
    for name,_,want in cases:
        end=at+len(want)
        commands.append((name,actual[at:end-1].decode().split("\0")))
        at=end
    return commands


def swift(commands):
    folder=work/"harvest"
    home=work/"swift-home"
    home.mkdir(exist_ok=True)
    host=dict(os.environ,HOME=str(home),CFFIXED_USER_HOME=str(home),CLANG_MODULE_CACHE_PATH=str(home/"clang"))
    sdk=subprocess.check_output(["xcrun","--sdk","iphonesimulator","--show-sdk-path"],text=True,env=host).strip()
    assert Path(sdk).is_dir()
    done=[]
    for name,words in commands:
        if name!="swift":continue
        argv=[s.replace("@SDK",sdk).replace("@ROOT",str(harvest.tree)) for s in words]
        assert argv[0]=="swiftc" and argv[-2]=="-o"
        out=(folder/argv[-1]).resolve()
        assert out.is_relative_to(folder)
        sources={s:sha256((folder/real).read_bytes()).hexdigest() for s,real in zip(words,argv) if s.endswith(".swift")}
        print("Swift",len(done)+1,out.name,flush=True)
        with (work/f"swift-{len(done)}.log").open("w") as log:
            status=subprocess.call(["xcrun",*argv,"-j1","-module-cache-path",str(home/"swift")],
                                   cwd=folder,env=host,stdout=log,stderr=subprocess.STDOUT)
        done.append(dict(output=words[-1],sources=sources,exit=status,bytes=out.stat().st_size if not status else None))
        (work/"swift.json").write_text(json.dumps(done,indent=2)+"\n")
    assert len(done)==37 and all(not row["exit"] and row["bytes"] for row in done)
    return done


def main():
    pin=compiler_guard.identity()
    text=(here/"requests.tsv").read_text()
    if "build" not in sys.argv:
        assert text==harvest.harvest(work/"harvest")
    rows=list(vectors(text))
    counts=Counter(row[0] for row in rows)
    assert counts==dict(swift=37,sign=34,spawn=3,launch=55)
    access=(here/"access.tsv").read_text()
    rows.extend(access_vectors(access))
    counts["access"]=14
    library()
    commands=consumer(rows)
    extra=list(validation())+list(access_limits())
    receipt=dict(**pin,exact3_pin=os.environ["EXACT3_PIN"],counts=counts,
                 inputs=sha256((text+access).encode()).hexdigest(),k=sha256(source().encode()).hexdigest(),
                 controls=len(extra),simulator="unobserved")
    if "swift" in sys.argv:
        receipt["swift"]=swift(commands)
    replay(rows+extra)
    compiler_guard.verify(pin)
    (work/("compiled.json" if "swift" in sys.argv else "replay.json")).write_text(json.dumps(receipt,indent=2)+"\n")


if __name__=="__main__":
    main()
