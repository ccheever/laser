import json, os, platform, shlex, shutil, subprocess, sys
from pathlib import Path

env=os.environ
root=Path.cwd()
rust=Path(env.get("RUST_TREE") or Path(env["LANE_ROOT"])/"rust")
d=Path(env["TMPDIR"])
target=Path(env["CARGO_TARGET_DIR"])
laser=env["LASER"]
report=dict(host=platform.platform(),rust_pin=env["EXACT3_PIN"],compiler_pin=env["K_PIN"],commands=[])
def run(*args,cwd=root,**options):
    cmd=shlex.join(map(str,args)).replace(str(rust),'$RUST_TREE').replace(str(target),'$CARGO_TARGET_DIR').replace(laser,'$LASER').replace(str(root),'.')
    print(cmd,flush=True)
    report["commands"].append(cmd)
    p=subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,**options)
    if p.returncode: print(p.stdout[:2400],flush=True)
    p.check_returncode()
    return p.stdout

def stock():
    quick=target/"gesture-quick"
    log=run("cargo","build","--message-format=json","--offline","--locked","--target-dir",quick,"--config",'profile.dev.package."*".opt-level=0',"--config","profile.dev.package.exact-num.opt-level=0","-p","exact-motion",cwd=rust)
    deps=sorted({str(Path(p).parent) for l in log.splitlines() for p in json.loads(l).get("filenames",[]) if p.endswith(".rlib")})
    lib=(rust/"apple/src/lib.rs").read_text()
    header=lib[lib.index("/// Flat C-ABI projection of one"):lib.index("pub mod gestures;")+len("pub mod gestures;")]
    (d/"stock").mkdir(exist_ok=True)
    (d/"stock/main.rs").write_text("use core::ffi::c_void;\n"+header+"\n"+Path("oracle/vectors.rs").read_text())
    shutil.copyfile(rust/"apple/src/gestures.rs",d/"stock/gestures.rs")
    run("rustc","--edition=2021","--cfg",'feature="gestures"',d/"stock/main.rs","--extern",f"exact_motion={quick}/debug/libexact_motion.rlib",*["-Ldependency="+p for p in deps],"-o",d/"harvest")
    vectors=run(d/"harvest")
    (d/"vectors.txt").write_text(vectors)
    if sys.argv[1:]==["record"]: Path("oracle/vectors.txt").write_text(vectors)
    assert vectors==Path("oracle/vectors.txt").read_text()
    return vectors

def replay(vectors):
    rows=[]
    for line in vectors.splitlines():
        name,state,*tags=line.split()
        assert name=="state"
        rows.append("pub fn test_step_%d() -> bool:"%len(rows))
        rows.append("\tvar tags: FixedArray[u32,32]=fixed_new()")
        for i,t in enumerate(tags): rows.append(f"\ttags[{i}]={t}")
        rows.append(f"\treturn apple_gesture_state(tags.as_slice().take({len(tags)}))=={state}")
    return "\n".join(rows)+"\n"

def main():
    report["rustc"]=run("rustc","--version").strip()
    shutil.copyfile("../types.lsrk",d/"types.lsrk")
    source='from "types.lsrk" import AppleGesture, AppleRequest, AppleCompletion, AppleProgress, AppleReorderRow\n'+"\n".join(Path(f).read_text() for f in Path("join").read_text().splitlines())
    src=d/"gestures.lsrk"
    src.write_text(source)
    v=json.loads(run(laser,"verify",src,"--lean","--json"))
    assert v["lean_certify_ok"]
    report["rung1"]=dict(approved=v["lean_approved_sites"],residual=v["lean_total_sites"]-v["lean_approved_sites"])
    run(laser,"build",src,"--release","--lean","--emit-abi",d,"--static-lib",d/"libgestures.a","--json")
    if env.get("APPLE_LIBRARIES"): Path(env["APPLE_LIBRARIES"]).write_text(str(d/"libgestures.a")+"\n")
    if sys.argv[1:]==["build"]: return
    vectors=stock()
    test=d/"traces.lsrk"
    test.write_text(source+replay(vectors))
    report["replay"]=json.loads(run(laser,"test",test,"--json"))

try:
    main()
finally:
    Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
