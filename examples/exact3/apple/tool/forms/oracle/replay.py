"""Render command comparisons and expose the actual request stream over the ABI."""
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys

here=Path(__file__).resolve().parent
group=here.parent
root=group.parent
sys.path.insert(0,str(root/"oracle"))
import compiler_guard
import native_report
from projections import selected

work=Path(os.environ["AT_WORK"]).resolve()
env=dict(os.environ)
if env.get("AT_SDKROOT"):
    env["SDKROOT"]=env["AT_SDKROOT"]


def providers():
    def take(path,names):
        return selected((root/"devices"/path).read_text(),names)
    return "\n".join([
        take("vendor/base/text.lsrk","base_find base_scalar base_validate"),
        take("vendor/base/json.lsrk","BASE_JSON_HEX base_escape base_quote"),
        take("vendor/base/number.lsrk","base_digits"),
        take("common.lsrk","at_devices_bad at_devices_put at_devices_decimal"),
        take("commands.lsrk","at_devices_args at_devices_arg at_simulator_launch at_simulator_install at_simulator_documents at_simulator_free_first"),
        take("tree.lsrk","at_simulator_tree")])+"\n"


def source():
    return providers()+"\n".join((group/file).read_text() for file in (group/"order").read_text().splitlines())


def pack(words):
    return b"".join(x.encode()+b"\0" for x in words)


def literal(v):
    if isinstance(v,bool):return str(v).lower()
    if isinstance(v,int):return str(v)
    s=v.encode() if isinstance(v,str) else v
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else f"\\x{b:02x}" for b in s)+'"'


def test(index,name,args,want):
    decl=[f"pub fn test_at_forms_{name}_{index}() -> bool:","\tfacets fuel"]
    fields=[k+": "+literal(v) for k,v in args.items()]
    size=len(want) if want is not None else 1024
    if isinstance(want,tuple):size,want=want
    decl.append(f"\tvar dst: FixedArray[u8,{size+1}]=fixed_new()")
    call="at_"+name+"("+", ".join(fields)+", edit d: dst.as_mut_slice().take_mut("
    if want is None:
        decl.append(f"\treturn {call}{size}))==at_devices_bad")
    elif size==0:
        decl.append(f"\treturn {call}0))==0")
    else:
        decl.extend([f"\tdst[{size}]=222",f"\tif {call}{size-1}))!=at_devices_bad: return false",
                     f"\tif {call}{size}))!={size}: return false",
                     f"\treturn dst[{size}]==222 and dst.as_slice().eq_at(0,{literal(want)})"])
    return "\n".join(decl)+"\n"


def run(*args):
    subprocess.run(args,cwd=work,env=env,check=True)


def replay(cases):
    tests="\n".join(test(i,*row) for i,row in enumerate(cases))
    (work/"suite.lsrk").write_text(source()+"\n"+tests)
    native_report.run(work,env,"suite.lsrk",len(cases))
    (work/"wasm.lsrk").write_text(source()+"\n"+tests.replace("pub fn test_at_", "@export_abi\npub fn test_at_"))
    run(env["LASER"],"build","wasm.lsrk","--release","--lean","--target=wasm32","-o","suite.wasm")
    run("node",root/"oracle/wasm.js","suite.wasm",str(len(cases)))


def consume(cases):
    (work/"forms.lsrk").write_text(source())
    run(env["LASER"],"build","forms.lsrk","--release","--lean","--static-lib","libforms.a","--emit-abi","abi")
    calls=[]
    for name,args,want in cases:
        fields=[literal(value) for value in args.values()]+["&mut dst"]
        calls.append(f'    let n=at_{name}({", ".join(fields)}).unwrap();\n    write(&dst[..n as usize]);')
    start="""#[path="abi/forms.rs"] mod forms;
use forms::*;
fn write(bytes:&[u8]){
    use std::io::Write;
    assert_eq!(bytes.last(),Some(&0));
    std::io::stdout().write_all(bytes).unwrap();
}
fn main(){
    let mut dst=[0u8;16384];
"""
    (work/"host.rs").write_text(start+"\n".join(calls)+"\n}\n")
    run("rustc","--edition=2021","host.rs","-L",".","-lstatic=forms","-o","host")
    actual=subprocess.check_output([work/"host"],cwd=work)
    assert actual==b"".join(want for _,_,want in cases)
    at=0
    commands=[]
    for name,_,want in cases:
        end=at+len(want)
        commands.append((name,actual[at:end-1].decode().split("\0")))
        at=end
    return commands
