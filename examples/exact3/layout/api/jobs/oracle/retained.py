"""Build persistent job owners separately from the lead's ordinary ABI."""
from pathlib import Path
import hashlib, json, os, platform, re, subprocess, sys, tempfile

root=Path(__file__).resolve().parent.parent/"owners"
api=Path(os.environ.get("LA_API", root.parent.parent)).resolve()
laser=os.environ["LASER"]
def digest(data):
    return hashlib.sha256(data).hexdigest()

def sources(name):
    result={}
    if name=="frame_page":
        # --owner permits record-only siblings. Use the producer's exact
        # declaration, including any future changes to the frame contract.
        src=(api/"shared/frames.lsrk").read_text()
        row,=re.findall(r"^pub record LaFramePayload:\n(?:\t[^\n]+\n)+",src,re.M)
        result["frame_types.lsrk"]=row
    result[name+".lsrk"]=(root/(name+".lsrk")).read_text()
    result[name+"_tests.lsrk"]=result[name+".lsrk"]+"\n"+(root/"tests"/(name+".lsrk")).read_text()
    return result

def build(name,folder,mode):
    inputs=sources(name)
    out=folder/name
    out.mkdir(parents=True,exist_ok=True)
    for path,src in inputs.items():
        (out/path).write_text(src)
    production=inputs[name+".lsrk"]
    owner,=re.findall(r"^owner (\w+):",production,re.M)
    tests=name+"_tests.lsrk"
    env=dict(os.environ,TMPDIR=str(out))
    if platform.system()=="Darwin": env["CCC_OVERRIDE_OPTIONS"]="x-fuse-ld=lld"
    commands=[]
    def run(*args):
        commands.append("laser "+" ".join(args)+" --json")
        p=subprocess.run([laser,*args,"--json"],cwd=out,env=env,stdout=subprocess.PIPE,text=True)
        if p.returncode: print(p.stdout[-2400:],file=sys.stderr)
        p.check_returncode()
        d=json.loads(p.stdout)
        if "--owner" in args:
            assert d["owner"]==owner and d["verification_mode"]=="lean4"
        else: assert d["ok"]
        return d
    if mode!="wasm":
        d=run("test",tests,"--target=native64")
        assert d["test_report_version"]==2 and not d["entry_errors"] and not d["fuel_exhausted"]
        assert [(e["path"],e["status"]) for e in d["entries"]]==[(tests,"complete")]
        assert set(d["arms"])=={"pilot","native-o3","native-asan-ubsan"}
        assert d["passed"]>0 and not d["failed"]
        if mode=="fast": return
    count=len(re.findall(r"^pub fn test_la_jobs_\w+\(",inputs[tests],re.M))
    if mode!="wasm": assert d["passed"]==count
    targets={}
    for target in (["wasm32"] if mode=="wasm" else ["native64","wasm32"]):
        data=run("verify",tests,"--target="+target,"--lean")
        assert data["lean_certify_ok"]
        a,t=data["lean_approved_sites"],data["lean_total_sites"]
        targets[target]=dict(approved=a,residual=t-a,total=t)
    run("build",tests,"--target=wasm32","--release","--lean","-o","test.wasm")
    node=root.parent/"oracle/wasm.mjs"
    assert int(subprocess.check_output(["node",node,"test.wasm",str(count)],cwd=out))==count
    if mode=="wasm": return
    native=run("build",name+".lsrk","--owner",owner,"--release","--lean","--emit-abi",".","--static-lib","lib"+name+".a")
    generated=0
    if mode in ("check","sample"):
        generated=1000000 if mode=="check" else 8192
        test=root/"tests"/(name+".rs")
        env["JOB_BINDING"]=str(out/(name+".rs"))
        subprocess.run(["rustc","--edition=2024","-O",test,"-Lnative="+str(out),
                        "-lstatic="+name,"-o","compare"],env=env,cwd=out,check=True)
        assert int(subprocess.check_output(["./compare",str(generated)],cwd=out))==generated
    return dict(owner=owner,generated=generated,native_owner=native["lean_ir"],inputs={k:digest(v.encode()) for k,v in inputs.items()},
                targets=targets,tests=count,arms=d["arms"],wasm=count,commands=commands)

def check_owners(folder,mode):
    results={}
    for file in sorted(root.glob("*.lsrk")):
        name=file.stem
        results[name]=build(name,folder,mode)
        print("Persistent owner",name,results[name]["targets"],results[name]["tests"])
    return results

if __name__=="__main__":
    name,mode=sys.argv[1:]
    with tempfile.TemporaryDirectory() as tmp:
        build(name,Path(tmp),mode)

