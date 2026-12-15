"""Reproduce the two known Swift inventory failures in the pinned tree."""
from native import d,rust,target
import os,subprocess

def stock_contracts():
    build=target/"debug/build"
    crates=["serde_json","toml"]
    libraries=[sorted((build/name).glob("*/out/lib"+name+"-*.rlib"))[0] for name in crates]
    env=dict(os.environ,CARGO_MANIFEST_DIR=str(rust/"apple"))
    cmd=["rustc","--edition=2021","--cfg","exact_native","--test",rust/"apple/tests/source_contract.rs"]
    for name,lib in zip(crates,libraries):
        cmd+=["--extern",name+"="+str(lib)]
    cmd+=["-Ldependency="+str(p) for p in sorted(build.glob("*/*/out"))]
    subprocess.run(cmd+["-o",d/"stock-contracts"],check=True,env=env)
    cases=["applier_and_swift_stay_within_their_ceilings","source_limits_and_session_ownership_hold"]
    p=subprocess.run([d/"stock-contracts","--exact",*cases],env=env,cwd=rust/"apple",
                     text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    return p.stdout,p.returncode

if __name__=="__main__":
    log,code=stock_contracts()
    print(log)
    raise SystemExit(code)
