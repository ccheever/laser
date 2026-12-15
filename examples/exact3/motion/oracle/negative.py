"""Prove that skipping K behind each reached public binding breaks the suite."""
from groups import inputs
import hashlib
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
        src=inputs()[name].read_text()
        for fn in re.findall(r"^(?:pub )?fn (motion_\w+)\(",src,re.M):
            owners[fn]=name
    generated=(abi/"motion.rs").read_text()
    counts={}
    bindings=set()
    def intercept(m):
        group=owners.get(m[1])
        if group is None:
            return m[0]
        bindings.add(m[1])
        counts[group]=counts.get(group,0)+1
        return m[0]+f'''
    let omit=std::env::var("MOTION_OMIT").unwrap_or_default();
    if omit.is_empty() {{
        static SEEN:std::sync::Once=std::sync::Once::new();
        SEEN.call_once(|| eprintln!("@MOTION_K@{m[1]}@"));
    }} else if omit=="{group}" || omit=="{m[1]}" {{
        return Err(LaserError::Fail(1215004));
    }}'''
    faulted=re.sub(r"pub fn (motion_\w+)\([^{]*?-> Result<[^{]*?\{",intercept,generated)
    assert set(counts)==set(owners.values())-{"gesture_arena_step","gesture_reorder_helpers"},counts
    src=work/"motion.rs"
    src.write_text(faulted)
    call("rustc","-O","--edition=2021","--crate-name","laser_motion","--crate-type","rlib",
         src,"-Lnative="+str(abi),"-lstatic=motion","--out-dir",work)
    flags=f"-Ldependency={work} --extern=laser_motion={work}/liblaser_motion.rlib"
    # Cargo does not track a replaced --extern at the same path.
    flags+=" -Cmetadata="+hashlib.sha256(faulted.encode()+(abi/"libmotion.a").read_bytes()).hexdigest()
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
    reached={}
    for binary in binaries:
        result=call(binary,"--nocapture","--test-threads=1",env={"MOTION_OMIT":""})
        passed+=sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed",result))
        for fn in re.findall(r"@MOTION_K@(motion_\w+)@",result):
            assert fn in bindings
            reached[fn]=binary
    assert reached and {owners[name] for name in reached}==set(counts),(len(reached),set(counts)-{owners[name] for name in reached})
    # If the adapter starts answering in Rust, the vanished call must
    # fail the control instead of silently shrinking the fault set.
    required=set(Path("oracle/required-bindings.txt").read_text().splitlines())
    assert required and required<=reached.keys(),sorted(required-reached.keys())
    # Each fault must fire in a test executable that called that binding
    # during the clean run. Do not accept unrelated compiler/test failures.
    def refuse(name,binary):
        try:
            call(binary,"--test-threads=2",env={"MOTION_OMIT":name})
        except RuntimeError as error:
            if "Fail(1215004)" in str(error) and "test result: FAILED" in str(error):
                return
            raise
        raise AssertionError("adapter skipped without detection: "+name)
    for group in sorted(counts):
        example=next(name for name in sorted(reached) if owners[name]==group)
        refuse(group,reached[example])
    for name in sorted(reached):
        refuse(name,reached[name])
    return {"controls_passed":passed,"refused_by_module":counts,
            "refused_individually":sorted(reached),"unreached":sorted(bindings-set(reached))}
