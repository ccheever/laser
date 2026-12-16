"""Check an importing K game with only the documented sibling files."""
import hashlib,json,os,re,shutil,subprocess as sp,sys
from pathlib import Path
from core_shapes import harvest,vectors
from replay import records
from native import work,laser

def run(*args):
    proc=sp.run(args,stdout=sp.PIPE,text=True)
    if proc.returncode:
        print(proc.stdout,file=sys.stderr)
        proc.check_returncode()
    return proc.stdout.strip()

def prepare(dst,verify=True):
    dst.mkdir(exist_ok=True)
    if verify:
        sp.run(["python3","shared/vendor.py",dst],check=True)
        for path in sorted(dst.glob("gdr_*.lsrk")):
            assert path.read_bytes()==(Path("shared")/path.name).read_bytes(),path.name
    files={}
    for src in [*sorted(Path("shared").glob("gdr_*.lsrk")),
                *(Path("vendor",k+".lsrk") for k in ("records","shapes","values"))]:
        if src.parent==Path("vendor") and verify:
            assert src.read_bytes()==(Path("../data/shared")/src.name).read_bytes(),src
        shutil.copyfile(src,dst/src.name)
        files[src.name]=hashlib.sha256(src.read_bytes()).hexdigest()
    return files

def client(text):
    # Import all public types from their home modules. Only the consumer
    # tests are combined. No implementation is pasted into the test root.
    src=Path("shared/core_test.lsrk").read_text()+vectors(text)
    src+="\n"+Path("shared/construct_test.lsrk").read_text()
    src+="\n"+Path("oracle/own_calls.lsrk").read_text()+"\n"+records()
    src+='\nfrom "gdr_codec.lsrk" import gdr_declare, gdr_decode, gdr_skip, gdr_evolve\n'
    src+='from "gdr_fields.lsrk" import GdrCall, GdrSlot, gdr_calls, gdr_slot, gdr_variant, gdr_print\n'
    imports={}
    def collect(m):
        imports.setdefault(m[1],set()).update(m[2].split(", "))
        return ""
    body=re.sub(r'^from "([^"]+)" import (.+)$',collect,src,flags=re.M)
    head="".join(f'from "{file}" import {", ".join(sorted(names))}\n' for file,names in imports.items())
    return head+re.sub(r'(?m)^(@export_abi\n)?pub fn test_', '@export_abi\npub fn test_',body)

def wasm(src,fast=False):
    out=src.with_suffix(".wasm")
    cmd=[laser,"build",src,"--lean","--dev" if fast else "--release","--target=wasm32",
         "--wasm-ld-arg","-z","--wasm-ld-arg","stack-size=1048576","-o",out,"--json"]
    result=json.loads(run(*cmd))
    assert result["ok"] and result["verification_mode"]=="lean4",result
    tests=run("node","oracle/wasm.mjs",out,"laser_test_")
    total=len(re.findall(r"(?m)^pub fn test_",src.read_text()))
    assert total>0 and tests==f"wasm32 {total} passed",tests
    return {"wasm":total,"lean_approved":result["lean_approved"],"lean_total":result["lean_total"]}

def verify(stock):
    dst=work/"shared"
    files=prepare(dst)
    text=Path("oracle/core_shapes.txt").read_text()
    if stock:
        if not (work/"rustc.json").exists(): sp.run(["python3","oracle/stock.py"],check=True)
        assert harvest(work)==text,"game/core shapes changed"
    src=dst/"client.lsrk"
    src.write_text(client(text))
    result=json.loads(run(laser,"test",src,"--json","--pilot-fuel","200000000"))
    assert result["ok"] and not result["fuel_exhausted"] and not result["entry_errors"]
    assert len(result["entries"])==1
    entry=result["entries"][0]
    assert Path(entry["path"]).resolve()==src.resolve() and entry["status"]=="complete"
    assert result["arms"]==["native-o3","native-asan-ubsan","pilot"]
    native=json.loads(run(laser,"build",src,"--release","--lean","--static-lib",dst/"client.a","--json"))
    assert native["ok"] and native["verification_mode"]=="lean4"
    evidence=wasm(src)
    evidence["native_lean"]={k:native[k] for k in ("lean_approved","lean_total")}
    assert result["passed"]==evidence["wasm"]
    version=run(laser,"--version")
    assert os.environ["K_PIN"] in version
    evidence.update(compiler=version,exact3=os.environ["EXACT3_PIN"],files=files,
        arms=result["arms"],tests=result["passed"],rust_shapes=len(text.splitlines()),
        declared_names=len({line.split()[1] for line in text.splitlines()}),
        command="./check.sh shared",rust_reharvested=stock,
        consumer_sha256=hashlib.sha256(src.read_bytes()).hexdigest())
    print("shared",evidence["tests"],"per arm including Wasm,",evidence["rust_shapes"],"shapes",flush=True)
    if stock: Path("oracle/shared-evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")

if __name__=="__main__":
    if "shared-sweep" in sys.argv:
        dst=work/"shared"
        prepare(dst,False)
        if "all" in sys.argv:
            src=dst/"client.lsrk"
            src.write_text(client(Path("oracle/core_shapes.txt").read_text()))
        elif "core" in sys.argv:
            src=dst/"client.lsrk"
            src.write_text(Path("shared/core_test.lsrk").read_text()+vectors(Path("oracle/core_shapes.txt").read_text()))
        else:
            src=dst/"construct_test.lsrk"
            shutil.copyfile("shared/construct_test.lsrk",src)
        print(wasm(src,True))
    else: verify("replay" not in sys.argv)
