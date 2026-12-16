"""Rebuild the reference in a disposable workspace and compare the committed vectors."""
import profiles, mutations
import json, os, platform, re, shutil, struct, subprocess, sys
from pathlib import Path

S = Path(os.environ["S"])
laser = os.environ["LASER"]
mode = sys.argv[1] if len(sys.argv)>1 else "check"
commands = []

def run(args, log, diagnostic=False, allowed=(0,), **kw):
    # The deliberate Vulkan timeout writes stderr during concurrent libtest results.
    p = subprocess.run(args, text=True, capture_output=True, **kw)
    if p.stderr:
        (S/(log+".stderr")).write_text(p.stderr)
        if args[:2]!=["cargo","test"] or p.returncode:
            p.stdout+="\n"+p.stderr
    (S/log).write_text(p.stdout)
    cmd = " ".join(map(str,args)).replace(str(S),"$S").replace(laser, "$LASER")
    cmd=cmd.replace(os.environ.get("RUST_TREE","<unset>"),"$RUST_TREE")
    if "GV_BYPASS" in kw.get("env",{}):
        cmd="GV_BYPASS="+kw["env"]["GV_BYPASS"]+" "+cmd
    commands.append(dict(command=cmd, exit=p.returncode))
    if diagnostic:
        # Report known upstream cross-target failures independently of the portable suite.
        errors=sorted(set(re.findall(r"^error\[E\d+\]: .+$",p.stdout,re.M)))
        if p.returncode and errors:
            commands[-1]["diagnostics"]=errors
            return errors
        if not p.returncode:
            return []
    if p.returncode not in allowed:
        print(p.stdout[-2500:], file=sys.stderr)
        raise SystemExit(p.returncode)
    if args[:2]==[laser,"test"]:
        import laser_report
        laser_report.check(json.loads(p.stdout),args[2])
    return p.stdout

def portable_profile_tests(tests):
    # Lift four tests intact. The rest of this support file needs adapter or driver code.
    body=(tests/"support/profile_tests.rs").read_text()
    parts=["use profile::Profile;\nmod portable_profile_tests {\n",
           "use crate::presentation_mode::{Paced, Plain};\nuse crate::profile::Path;\nuse ash::vk;\nuse std::ffi::CStr;\n"]
    for name in (
        "seeded_missing_robust_buffer_access_refuses_the_adapter",
        "a_device_below_vulkan_1_3_reads_creation_feedback_only_through_the_extension_it_offers",
        "the_profile_enables_only_listed_display_timing_with_swapchain_support",
        "plain_android_profile_does_not_probe_or_request_display_timing",
    ):
        start=body.index("#[test]\nfn "+name+"()")
        parts.append(body[start:body.index("\n}",start)+2]+"\n")
    return "".join(parts)+"}\n"

def harvest():
    gpu = Path(os.environ["RUST_TREE"]).resolve()/"gpu"
    tree = S/"reference"
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(gpu,tree,ignore=shutil.ignore_patterns("target",".git"))
    tests=tree/"vulkan/tests"
    (tests/"gv_core.rs").write_text((tests/"presentation.rs").read_text()+"\n"+Path("oracle/harvest.rs").read_text()+portable_profile_tests(tests))
    shutil.copyfile("oracle/timing.rs",tests/"gv_time.rs")
    shutil.copyfile("oracle/profile.rs",tests/"gv_profile.rs")
    args=["cargo","test","--manifest-path",tree/"Cargo.toml","--locked","--offline","-p","exact-gpu-vulkan","--test","gv_core","--features","surface-tests"]
    result=run(args,"harvest.log",env={**os.environ,"GV_VECTORS":str(S/"vectors")})
    assert "test gv_harvest ... ok" in result and result.count("test portable_profile_tests::")==4
    return sum(map(int,re.findall(r'test result: ok\. (\d+) passed',result)))

def replay():
    tests=[]
    traces={}
    profile_rows=[]
    slots=bytearray()
    count=0
    timing=0
    conversions=0
    for line in Path("oracle/vectors").read_text().splitlines():
        op,*data=line.split()
        if op=="profile":
            profile_rows.append(profiles.encode(data))
            count+=1
        elif op=="slot":
            slots.extend(struct.pack("<III8Q",*map(int,data)))
            count+=1
        elif op=="trace":
            name=data[0]
            traces[name]=bytearray()
        elif op=="time":
            timing+=1
            event=list(map(int,data))
            traces[name].extend(struct.pack("<IIQQIIIIQ"+"Q"*(len(event)-9), *event))
            count+=1
        elif op=="enum":
            kind,*values=map(int,data)
            tags=[1,2,4] if kind==1 else range(len(values))
            body=[f"pub fn test_gv_enum_{kind}() -> bool:"]
            for v,w in zip(tags,values,strict=True):
                body.append(f"\tif gv_convert(kind: {kind}, value: {v})!={w}: return false")
            for bad in ([0,3,5] if kind==1 else [len(values)]):
                body.append(f"\tif gv_convert(kind: {kind}, value: {bad})!=4294967295: return false")
            body.append("\treturn true\n")
            tests.append("\n".join(body))
            conversions+=len(values)
            count+=len(values)
        elif op=="buffer":
            values=list(map(int,data))
            assert len(values)==128
            b="".join(f"\\x{x:02x}" for x in b"".join(v.to_bytes(4,"little") for v in values))
            tests.append(f"""pub fn test_gv_buffer() -> bool:
	facets fuel
	let wanted=b"{b}"
	for i in 0..<128:
		if gv_buffer_usage(i)!=wanted.read_u32_le(i*4): return false
	return true
""")
            conversions+=len(values)
            count+=len(values)
        elif op=="texture":
            fmt,samples,present,*values=map(int,data)
            assert len(values)==64
            b="".join(f"\\x{x:02x}" for x in values)
            tests.append(f'''pub fn test_gv_texture_{fmt}_{samples}_{present}() -> bool:
	facets fuel
	let wanted=b"{b}"
	for i in 0..<64:
		if gv_texture_usage(fmt: {fmt}, samples: {samples}, usage: i, presentation: {present})!=as_u32(wanted[i]): return false
	return true
''')
            conversions+=len(values)
            count+=len(values)
        else:
            raise ValueError(op)
    tests.append("""pub fn test_gv_bad_conversion() -> bool:
	return gv_convert(kind: 17, value: 0)==4294967295 and gv_convert(kind: 0, value: 4294967295)==4294967295
""")
    end_convert=len(tests)
    assert count and traces
    tests.append(Path("oracle/timing_tests.lsrk").read_text())
    for name,data in traces.items():
        b="".join(f"\\x{x:02x}" for x in data)
        tests.append(f'pub fn test_gv_time_{name}() -> bool:\n\treturn gv_test_time(b"{b}")\n')
    end_timing=len(tests)
    assert slots
    tests.append(Path("oracle/slots_tests.lsrk").read_text())
    b="".join(f"\\x{x:02x}" for x in slots)
    tests.append(f'pub fn test_gv_slot_trace() -> bool:\n\treturn gv_test_slots(b"{b}")\n')
    end_slots=len(tests)
    assert len(profile_rows)==493 and count==7301
    tests.append(Path("oracle/profile_tests.lsrk").read_text())
    tests.extend(profiles.tests(profile_rows))
    # Isolate each source for mutation testing, retaining its exact replay cases.
    helper=tests[end_convert].split("\n\n")[0]+"\n\n"
    shared=Path("shared.lsrk").read_text()
    for name,prefix,body in [
        ("convert","",tests[:end_convert]),
        ("timing",shared,tests[end_convert:end_timing]),
        ("slots",shared,[helper]+tests[end_timing:end_slots]),
        ("profile",shared+(S/"providers.lsrk").read_text(),tests[end_slots:]),
    ]:
        (S/(name+".prefix")).write_text(prefix)
        (S/(name+".tests")).write_text("\n"+"\n".join(body))
    (S/"replay.lsrk").write_text((S/"gv.lsrk").read_text()+"\n".join(tests))
    report=json.loads(run([laser,"test",S/"replay.lsrk","--json"],"test.log"))
    assert report["ok"] and report["passed"]==len(tests) and len(report["arms"])==3
    print(count,"vectors",report,flush=True)
    by_file=dict(convert=conversions,timing=timing,slots=len(slots)//76,profile=len(profile_rows))
    assert by_file==dict(convert=6362,timing=228,slots=218,profile=493)
    assert sum(by_file.values())==count and len(traces)==4
    return dict(vectors=count,by_file=by_file,tests=report["passed"],arms=report["arms"])

def build():
    table=Path("vendor/device/table.lsrk").read_text()
    start=table.index("pub fn gd_has(")
    shutil.copyfile("shared.lsrk",S/"shared.lsrk")
    prefix=Path("vendor/base/006/radix.lsrk").read_text()+table[start:table.index("\n\n",start)]+"\n\n"
    (S/"providers.lsrk").write_text(prefix)
    src='from "shared.lsrk" import GvTiming, GvResult, GvSlot\n'+prefix+"\n".join(Path("core",p).read_text() for p in Path("core/join.txt").read_text().splitlines())
    (S/"gv.lsrk").write_text(src+"\n")
    r=run([laser,"build",S/"gv.lsrk","--lean","--release","--emit-abi",S/"abi","--static-lib",S/"libgv.a"],"lean.log")
    print(r.splitlines()[0],file=sys.stderr)
    elided,emitted=map(int,re.search(r'elided=(\d+), emitted=(\d+)',r).groups())
    assert "LEAN" in r or "Lean" in r
    proof=re.search(r"(\d+)/(\d+) CheckIr sites approved by Lean",r)
    proof=proof or re.search(r"LEAN (\d+)/(\d+)",r)
    approved,total=map(int,proof.groups()) if proof else (0,0)
    assert proof or "Lean CheckIr (no sites)" in r
    owner = 'from "shared.lsrk" import GvSlot\n' + Path("core/slots.lsrk").read_text()
    (S/"gvslots.lsrk").write_text(owner + Path("oracle/adapter/slots_owner.lsrk").read_text())
    run([laser,"build",S/"gvslots.lsrk","--owner","GvSlots","--release","--lean","--emit-abi",S/"slotabi","--static-lib",S/"libgvslots.a"],"owner.log")
    return dict(owner="GvSlots",approved=approved,total=total,unapproved=total-approved,checks_elided=elided,residual=emitted)

if mode not in ("record","integration","check","test","bench","mutations"):
    sys.exit("use check, record, test, mutations, integration or bench")
if mode in ("record","integration","check"):
    from inventory import inventory
    scope=inventory()
    n=harvest()
    if mode=="record":
        shutil.copyfile(S/"vectors","oracle/vectors")
        sys.exit(0)
    assert (S/"vectors").read_bytes()==Path("oracle/vectors").read_bytes(), "Rust vectors changed"
lean=build()
if mode=="bench":
    from bench import benchmark
    benchmark(S,run)
    sys.exit(0)
if mode in ("integration","check"):
    from integration import integrate
    integration=integrate(S,run)
    print("integration",integration,flush=True)
    if mode=="integration": sys.exit(0)
stats=replay()
if mode in ("check","mutations"):
    campaigns=mutations.campaigns()
    explicit_records={}
    targeted=mutations.targeted(S,explicit_records)
    print("targeted refusals",targeted)
if mode=="check":
    rustc=run(["rustc","--version"],"rustc.log").strip()
    channel=re.search(r'channel\s*=\s*"([^"]+)"',(Path(os.environ["RUST_TREE"])/"rust-toolchain.toml").read_text())[1]
    assert rustc.split()[1]==channel
    for key in ("EXACT3_PIN","K_PIN"):
        assert re.fullmatch(r"[a-f0-9]{40}",os.environ[key])
    data=dict(exact3=os.environ["EXACT3_PIN"],compiler=os.environ["K_PIN"],
              inventory=scope,rustc=rustc,host=[platform.system(),platform.machine()],
              rust_harness_tests=n,commands=commands,rung1=lean,rung2=stats,mutations=targeted,explicit_records=explicit_records,kmutate=campaigns,integration=integration)
    Path("evidence.json").write_text(json.dumps(data,indent=2)+"\n")
