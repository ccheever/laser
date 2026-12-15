"""Prove that skipping K behind each public adapter module breaks the suite."""
import json
from pathlib import Path
import re


def omissions(abi,d,target,files,call):
    work=d/"omission"
    work.mkdir(exist_ok=True)
    owners={}
    for name in files:
        if "/" in name or name in ("wasm_runtime","types"):
            continue
        src=Path(name+".lsrk").read_text()
        for fn in re.findall(r"^(?:pub )?fn (motion_\w+)\(",src,re.M):
            owners[fn]=name
    generated=(abi/"motion.rs").read_text()
    counts={}
    def intercept(m):
        group=owners.get(m[1])
        if group is None:
            return m[0]
        counts[group]=counts.get(group,0)+1
        return m[0]+f'''
    if std::env::var("MOTION_OMIT").as_deref()==Ok("{group}") {{
        return Err(LaserError::Fail(1215004));
    }}'''
    faulted=re.sub(r"pub fn (motion_\w+)\([^{]*?-> Result<[^{]*?\{",intercept,generated)
    assert set(counts)==set(owners.values())-{"gesture_arena_step","gesture_reorder_helpers"},counts
    src=work/"motion.rs"
    src.write_text(faulted)
    call("rustc","-O","--edition=2021","--crate-name","laser_motion","--crate-type","rlib",
         src,"-Lnative="+str(abi),"-lstatic=motion","--out-dir",work)
    flags=f"-Ldependency={work} --extern=laser_motion={work}/liblaser_motion.rlib"
    log=call("cargo","test","--locked","--offline","--manifest-path",d/"integrated/Cargo.toml",
             "--target-dir",target/"omission","-p","exact-motion","--lib","--tests","--no-run","--message-format=json",
             env={"RUSTFLAGS":flags,"RUSTDOCFLAGS":flags})
    binaries=[]
    for line in log.splitlines():
        if not line.startswith("{"):
            continue
        artifact=json.loads(line)
        if artifact.get("reason")=="compiler-artifact" and artifact.get("executable"):
            binaries.append(artifact["executable"])
    assert binaries
    passed=0
    invoked={}
    for binary in binaries:
        result=call(binary,"--test-threads=2",env={"MOTION_OMIT":""})
        passed+=sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed",result))
    for group in sorted(counts):
        for binary in binaries:
            try:
                result=call(binary,"--test-threads=2",env={"MOTION_OMIT":group})
            except RuntimeError as error:
                if "Fail(1215004)" not in str(error) or "test result: FAILED" not in str(error):
                    raise
                invoked[group]=counts[group]
                break
    assert set(invoked)==set(counts),sorted(set(counts)-set(invoked))
    return {"controls_passed":passed,"refused_by_module":invoked}
