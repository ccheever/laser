"""Prove that skipping K behind each reached public binding breaks the suite."""
from groups import inputs
from adapter_probes import public_cases,edges
from cargo_reports import cargo_libraries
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
    # Keep the call and all buffer edits. Change only its successful
    # return value, then require a mismatch in the original test suite.
    replacements={
        "motion_clock_find":"Default::default()",
        "motion_clock_apply":"MotionClockEdit {code: 1, words: 0, bytes: 0}",
        "motion_clock_pending":"!out_ret",
        "motion_clock_start":"false",
        "motion_engine_join_clocks":"0",
        "motion_engine_timeline_bound":"u32::MAX",
        "motion_engine_set_animation_timeline":"Default::default()",
        "motion_timeline_read":"Default::default()",
        "motion_timeline_count":"0",
        "motion_timeline_horizontal":"!out_ret",
    }
    for name,expr in replacements.items():
        start=generated.index("pub fn "+name+"(")
        end=generated.index("\n}",start)
        part=generated[start:end]
        assert part.count("Ok(out_ret)")==1,name
        swap=f'if omit=="answer:{name}" {{ return Ok({expr}); }}\n    Ok(out_ret)'
        generated=generated[:start]+part.replace("Ok(out_ret)",swap)+generated[end:]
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
    # Some public interfaces and private state are absent from the
    # unmodified tests. Route the original observers through the same
    # fault-enabled bindings, separately from the original suite.
    stock=cargo_libraries(call("cargo","build","--locked","--offline",
                               "--manifest-path",d/"stock/Cargo.toml","--target-dir",target/"stock",
                               "-p","exact-motion","--message-format=json"))
    public,counts_by_capture=public_cases(d,work,stock["libm"],call)
    private,edge_binary,observations=edges(d,work,stock,call)
    targets={name:(binary,["--test-threads=2"]) for name,binary in reached.items()}
    for name in public:
        targets.setdefault(name,public[name])
    for name in private:
        targets.setdefault(name,(edge_binary,[]))
    # Baseline coverage must not shrink if someone removes a K call.
    # Each reference in the current adapter also needs a runtime case.
    required=set(Path("oracle/required-bindings.txt").read_text().splitlines())
    references=set()
    for src in (d/"integrated/motion/src").rglob("*.rs"):
        references.update(re.findall(r"\bmotion_\w+\b",src.read_text()))
    missing=(required | (references & bindings))-targets.keys()
    assert required and not missing and targets.keys()<=bindings,sorted(missing)

    def refuse(name,binary,args):
        try:
            call(binary,*args,env={"MOTION_OMIT":name})
        except RuntimeError as error:
            if "Fail(1215004)" in str(error) and (not args or "test result: FAILED" in str(error)):
                return
            raise
        raise AssertionError("adapter skipped without detection: "+name)
    for group in sorted(counts):
        example=next(name for name in sorted(reached) if owners[name]==group)
        refuse(group,*targets[example])
    for name in sorted(targets):
        refuse(name,*targets[name])
    assert replacements.keys()<=reached.keys(),replacements.keys()-reached.keys()
    mismatches={}
    for name in sorted(replacements):
        try:
            call(reached[name],"--test-threads=1",env={"MOTION_OMIT":"answer:"+name})
        except RuntimeError as error:
            log=str(error)
            failed=re.findall(r"^test (\S+) \.\.\. FAILED$",log,re.M)
            assert failed and "test result: FAILED" in log and "Fail(1215004)" not in log,log[-900:]
            mismatches[name]=failed
        else:
            raise AssertionError("replacement answer was accepted: "+name)
    return {"replaced_answers":mismatches,"controls_passed":passed,"refused_by_module":counts,
            "motion_suite":sorted(reached),
            "extra_public":sorted(public.keys()-reached.keys()),
            "extra_edges":sorted(private-reached.keys()-public.keys()),
            "public_probe_rows":counts_by_capture,"edge_observations":observations,
            "refused_individually":sorted(targets),
            "unreferenced":sorted(bindings-targets.keys())}
