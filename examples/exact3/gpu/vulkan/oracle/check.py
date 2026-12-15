"""Rebuild the reference in a disposable workspace and compare the committed vectors."""
import profiles
import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

S = Path(os.environ["S"])
laser = os.environ["LASER"]
mode = sys.argv[1] if len(sys.argv)>1 else "check"
commands = []

def run(args, log, **kw):
    p = subprocess.run(args, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, **kw)
    (S/log).write_text(p.stdout)
    cmd = " ".join(map(str,args)).replace(str(S),"$S").replace(laser, "$LASER")
    cmd=cmd.replace(os.environ.get("RUST_TREE","<unset>"),"$RUST_TREE")
    commands.append(dict(command=cmd, exit=p.returncode))
    if p.returncode:
        print(p.stdout[-2500:], file=sys.stderr)
        raise SystemExit(p.returncode)
    return p.stdout

def harvest():
    gpu = Path(os.environ["RUST_TREE"]).resolve()/"gpu"
    tree = S/"reference"
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(gpu,tree,ignore=shutil.ignore_patterns("target",".git"))
    tests=tree/"vulkan/tests"
    (tests/"gv_core.rs").write_text((tests/"presentation.rs").read_text()+"\n"+Path("oracle/harvest.rs").read_text())
    shutil.copyfile("oracle/timing.rs",tests/"gv_time.rs")
    shutil.copyfile("oracle/profile.rs",tests/"gv_profile.rs")
    args=["cargo","test","--manifest-path",tree/"Cargo.toml","--locked","--offline","-p","exact-gpu-vulkan","--test","gv_core","--features","surface-tests"]
    result=run(args,"harvest.log",env={**os.environ,"GV_VECTORS":str(S/"vectors")})
    assert "test gv_harvest ... ok" in result
    return sum(map(int,re.findall(r'test result: ok\. (\d+) passed',result)))

def replay():
    tests=[]
    traces={}
    profile_rows=[]
    slots=bytearray()
    count=0
    for line in Path("oracle/vectors").read_text().splitlines():
        op,*data=line.split()
        if op=="profile":
            profile_rows.append(profiles.encode(data))
            count+=1
        elif op=="slot":
            import struct
            slots.extend(struct.pack("<III8Q",*map(int,data)))
            count+=1
        elif op=="trace":
            name=data[0]
            traces[name]=bytearray()
        elif op=="time":
            import struct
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
            count+=len(values)
        else:
            raise ValueError(op)
    tests.append("""pub fn test_gv_bad_conversion() -> bool:
	return gv_convert(kind: 17, value: 0)==4294967295 and gv_convert(kind: 0, value: 4294967295)==4294967295
""")
    assert count and traces
    tests.append(Path("oracle/timing_tests.lsrk").read_text())
    for name,data in traces.items():
        b="".join(f"\\x{x:02x}" for x in data)
        tests.append(f'pub fn test_gv_time_{name}() -> bool:\n\treturn gv_test_time(b"{b}")\n')
    assert slots
    tests.append(Path("oracle/slots_tests.lsrk").read_text())
    b="".join(f"\\x{x:02x}" for x in slots)
    tests.append(f'pub fn test_gv_slot_trace() -> bool:\n\treturn gv_test_slots(b"{b}")\n')
    assert len(profile_rows)==493 and count==7301
    tests.append(Path("oracle/profile_tests.lsrk").read_text())
    tests.extend(profiles.tests(profile_rows))
    (S/"replay.lsrk").write_text((S/"gv.lsrk").read_text()+"\n".join(tests))
    report=json.loads(run([laser,"test",S/"replay.lsrk","--json"],"test.log"))
    assert report["ok"] and report["passed"]==len(tests) and len(report["arms"])==3
    print(count,"vectors",report)
    return dict(vectors=count,tests=report["passed"],arms=report["arms"])

def build():
    table=Path("vendor/device/table.lsrk").read_text()
    start=table.index("pub fn gd_has(")
    prefix=Path("shared.lsrk").read_text()+Path("vendor/base/005/radix.lsrk").read_text()+table[start:table.index("\n\n",start)]+"\n\n"
    (S/"schema.lsrk").write_text(prefix)
    src=prefix+"\n".join(Path("core",p).read_text() for p in Path("core/join.txt").read_text().splitlines())
    (S/"gv.lsrk").write_text(src+"\n")
    r=run([laser,"build",S/"gv.lsrk","--lean","--release","--emit-abi",S/"abi","--static-lib",S/"libgv.a"],"lean.log")
    print(r.splitlines()[0],file=sys.stderr)
    elided,emitted=map(int,re.search(r'elided=(\d+), emitted=(\d+)',r).groups())
    assert "Lean" in r
    proof=re.search(r"(\d+)/(\d+) CheckIr sites approved by Lean",r)
    approved,total=map(int,proof.groups()) if proof else (0,0)
    assert proof or "Lean CheckIr (no sites)" in r
    (S/"gvslots.lsrk").write_text("".join(Path(p).read_text() for p in ["shared.lsrk","core/slots.lsrk","oracle/adapter/slots_owner.lsrk"]))
    run([laser,"build",S/"gvslots.lsrk","--owner","GvSlots","--release","--lean","--emit-abi",S/"slotabi","--static-lib",S/"libgvslots.a"],"owner.log")
    return dict(owner="GvSlots",approved=approved,total=total,unapproved=total-approved,checks_elided=elided,residual=emitted)

def mutations():
    refused={}
    for name,old,new in [("drop presentation copy","flags=flags|5","flags=flags|4"),
                         ("buffer indirect","flags=flags|256","flags=flags|128"),
                         ("ignore zero actual time","if at==0: return gv_core_one","if at==1: return gv_core_one"),
                         ("unbounded timing queue","if n==10:","if n==11:"),
                         ("expiry equality","at>=q[p+2]","at>q[p+2]"),
                         ("miss fourth word","row.d==item.d","row.d==row.d"),
                         ("map lower bound","row.key<key","row.key<=key"),
                         ("format table",r'\x25\x2b',r'\x26\x2b')]:
        src=(S/"replay.lsrk").read_text()
        assert src.count(old)==1
        (S/"fault.lsrk").write_text(src.replace(old,new))
        p=subprocess.run([laser,"test",S/"fault.lsrk","--json"],capture_output=True,text=True)
        stats=json.loads(p.stdout)
        assert p.returncode and stats["failed"]>0, name
        refused[name]=stats["failed"]
    return refused

if mode in ("record","integration","check"):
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
    print(integration)
    if mode=="integration": sys.exit(0)
stats=replay()
if mode=="check":
    data=dict(exact3=os.environ["EXACT3_PIN"],compiler=os.environ["K_PIN"],
              rustc=run(["rustc","--version"],"rustc.log").strip(),host=[platform.system(),platform.machine()],
              rust_harness_tests=n,commands=commands,rung1=lean,rung2=stats,mutations=mutations(),integration=integration)
    Path("evidence.json").write_text(json.dumps(data,indent=2)+"\n")
