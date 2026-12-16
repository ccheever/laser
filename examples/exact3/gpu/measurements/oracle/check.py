"""Build committed K independently. Regenerate test inputs only for comparison."""
import csv, hashlib, json, os, platform, re, shlex, shutil, subprocess, sys, tempfile
from pathlib import Path
import controls, generated, provenance, traces, faults, sweep, fixtures, arms, integration, harvest, lzma
env = os.environ
mode = sys.argv[1:]
if mode not in ([], ["bench"], ["sweep"], ["build"]):
    sys.exit("usage: ./check.sh [build|bench|sweep]")
if mode in ([], ["bench"]) and not env.get("RUST_TREE"):
    sys.exit("Set RUST_TREE to the pinned Rust checkout for comparisons.")
if "CARGO_TARGET_DIR" not in env:
    env["CARGO_TARGET_DIR"] = tempfile.mkdtemp(prefix="measurements-")
target = Path(env["CARGO_TARGET_DIR"]).resolve()
env.setdefault("LASER_CACHE_DIR", str(target/"laser-cache"))
env["CARGO_PROFILE_RELEASE_LTO"]="false"
work = target / "gpu-measurements"
work.mkdir(parents=True, exist_ok=True)
tmp = tempfile.TemporaryDirectory(dir=work)
env["TMPDIR"] = tmp.name
if sys.platform=="darwin":
    # Apple's ld understands the host SDK's arm64e.x1 TAPI stubs.
    Path(tmp.name,"ld64.lld").symlink_to(subprocess.check_output(["xcrun","--find","ld"],text=True).strip())
    env["PATH"]=tmp.name+os.pathsep+env["PATH"]
laser = env["LASER"]
src = work / "measure.lsrk"
abi = work / "abi"
rust = Path(env.get("RUST_TREE", tmp.name)).resolve()
ref = rust/"gpu/measurements"
report = dict(host=platform.platform())
section = report["tools"] = {}
def run(*args, reject=False, cwd=None, observe=False):
    cmd = shlex.join(list(map(str,args)))
    for name, label in [(laser,"$LASER"),(str(target),"$CARGO_TARGET_DIR"),(str(rust),"$RUST_TREE")]:
        cmd = cmd.replace(name,label)
    print(cmd,flush=True)
    section.setdefault("commands",[]).append(cmd)
    (work/"progress.json").write_text(json.dumps(report,indent=2)+"\n")
    p = subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    if observe: return p
    if bool(p.returncode) != reject:
        raise RuntimeError((p.stdout+p.stderr)[-3500:])
    return p.stdout

def join():
    return "".join(re.sub(r"(?m)^from .*\n","",Path(f).read_text()).replace("pub record ","record ")+"\n"
                   for f in Path("order").read_text().split())
pages=Path("pages.lsrk").read_text().replace("pub record ","record ")
raw = join() + pages + Path("wide.lsrk").read_text() + Path("admit.lsrk").read_text() + Path("stream.lsrk").read_text()

def build():
    src.write_text(raw)
    if abi.exists(): shutil.rmtree(abi)
    run(laser,"build",src,"--release","--lean","--emit-abi",abi,"--static-lib",abi/"libmeasure.a")

def oracle():
    for name in ["admission","frame_bar","frame_bar_tests"]:
        shutil.copyfile(ref/(name+".rs"),work/(name+".rs"))
    shutil.copyfile("oracle/threshold.rs",work/"threshold.rs")
    run("rustc","--edition=2024","-Awarnings",work/"threshold.rs","-o",work/"threshold")
    data=run(work/"threshold")
    (work/"threshold.lsrk").write_text(data)
    assert data==Path("oracle/threshold.lsrk").read_text()
    return data

def bench():
    for f in ["admission","frame_bar"]:
        shutil.copyfile(ref/(f+".rs"),work/(f+".rs"))
    shutil.copyfile("oracle/bench.rs",work/"bench.rs")
    env["GM_ABI"]=str(abi/"measure.rs")
    run("rustc","--edition=2024","-Awarnings","-O",work/"bench.rs","-Lnative="+str(abi),"-lstatic=measure","-o",work/"bench")
    lines=["workload,pair,rust_ns,k_ns,rust_rss_KiB,k_rss_KiB,misses"]
    for i in range(9):
        times={}
        rss={}
        for name in (["rust","k"] if i%2==0 else ["k","rust"]):
            proc=subprocess.Popen([work/"bench",name],stdout=subprocess.PIPE,text=True)
            _,status,usage=os.wait4(proc.pid,0)
            proc.returncode=os.waitstatus_to_exitcode(status)
            assert proc.returncode==0
            times[name],misses=map(int,proc.stdout.read().split())
            if name==("rust" if i%2==0 else "k"): expected=misses
            assert expected==misses
            rss[name]=usage.ru_maxrss//(1024 if sys.platform=="darwin" else 1)
        lines.append("threshold_200000,%d,%d,%d,%d,%d,%d"%(i,times["rust"],times["k"],rss["rust"],rss["k"],misses))
    result="\n".join(lines)+"\n"
    print(result)
    (work/"bench.csv").write_text(result)

def records():
    section["harvest_tests"],section["records"]=harvest.harvest(ref,work,run)
    shutil.copyfile("oracle/records.rs",work/"records.rs")
    run("rustc","--edition=2024","-Awarnings","-O",work/"records.rs","-o",work/"records")
    with (work/"inputs").open("rb") as f:
        data=subprocess.check_output([work/"records"],stdin=f)
    section["commands"].append("records < inputs")
    assert data==lzma.decompress(Path("oracle/records.xz").read_bytes())
    section["records_sha256"]=hashlib.sha256(data).hexdigest()
    section["frames"]=arms.frames(work,run)
    section["reports"]=arms.reports(work,run)

def coverage():
    rows=list(csv.DictReader(Path("coverage.csv").open()))
    actual={str(p.relative_to(rust)):p.read_bytes().count(b"\n") for p in ref.rglob("*.rs")}
    assert len(rows)==len(actual) and {r["rust_path"]:int(r["rust_lines"]) for r in rows}==actual
    totals={}
    for r in rows:
        if r["kind"]=="test": assert r["status"]=="replayed"
        assert all(Path(p).is_file() for p in r["k_paths"].split())
        bucket=totals.setdefault(r["rung"],dict(files=0,lines=0))
        bucket["files"]+=1
        bucket["lines"]+=actual[r["rust_path"]]
    return totals

def main():
    global section
    if mode==["sweep"]:
        sweep.sweep(work)
        return
    if mode==["build"]:
        build()
        fixtures.compile_lib(work,run)
        return
    report["compiler"]=run(laser,"--version").strip()
    report["compiler_pin"]=re.search("git=([0-9a-f]+)",report["compiler"])[1]
    assert report["compiler_pin"]==env.setdefault("K_PIN",report["compiler_pin"])
    report["rust_pin"]=run("git","-C",rust,"rev-parse","HEAD").strip() if (rust/".git").exists() else env["EXACT3_PIN"]
    report["rustc"]=run("rustc","--version").strip()
    report["source_sha256"]=hashlib.sha256(raw.encode()).hexdigest()
    section=report["rung1"]={}
    build()
    if mode==["bench"]:
        bench()
        return
    report["coverage"]=coverage()
    report["base"]=run("python3","../../base/refresh.py","vendor/base").strip().replace(str(Path.cwd())+"/","")
    print(report["base"],flush=True)
    v=json.loads(run(laser,"verify",src,"--lean","--json"))
    assert v["ok"] and v["lean_certify_ok"]
    n=v["lean_approved_sites"]
    section.update(approved=n,residual=v["lean_total_sites"]-n)
    link=fixtures.compile_lib(work,run)
    fixture=work/"fixture.lsrk"
    v=json.loads(run(laser,"verify",fixture,"--lean","--json"))
    assert v["ok"] and v["lean_certify_ok"]
    n=v["lean_approved_sites"]
    section["fixture"]=dict(approved=n,residual=v["lean_total_sites"]-n,
        source_sha256=hashlib.sha256(fixture.read_bytes()).hexdigest())
    section=report["rung2"]={}
    run("rustc","--edition=2024","-O","oracle/unicode.rs","-o",work/"unicode")
    assert run(work/"unicode")==Path("unicode.lsrk").read_text()
    data=oracle()
    test=work/"test.lsrk"
    test.write_text(raw+data)
    t=json.loads(run(laser,"test",test,"--native-timeout-ms","3600000","--json"))
    assert t["ok"] and t["passed"]==data.count("pub fn test_")>0
    assert [e["status"] for e in t["entries"]]==["complete"]
    assert [x["name"] for x in t["entries"][0]["tests"]]==re.findall(r"^pub fn (test_\w+)\(",data,re.M)
    assert all(x["status"]=="passed" for x in t["entries"][0]["tests"])
    assert set(t["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    section.update(tests=t["passed"],arms=t["arms"])
    mutant=work/"mutant.lsrk"
    mutant.write_text(raw.replace("pair.native>limit","pair.native>=limit")+data)
    bad=json.loads(run(laser,"test",mutant,"--native-timeout-ms","3600000","--json",reject=True))
    assert bad["failed"]>0 and [e["status"] for e in bad["entries"]]==["complete"] and bad["fuel_exhausted"]==0
    section["threshold_equality_mutant_failures"]=bad["failed"]
    shutil.copyfile("oracle/wide.rs",work/"wide.rs")
    run("rustc","-Awarnings","--edition=2024","-O",work/"wide.rs","-o",work/"wide")
    wide=run(work/"wide")
    assert wide==Path("oracle/wide.lsrk").read_text()
    section["wide"]=arms.replay(work/"wide_test.lsrk",raw+wide,run)
    section["boundaries"]=arms.replay(work/"edges.lsrk",join()+Path("oracle/edges.lsrk").read_text()+Path("oracle/limits.lsrk").read_text()+Path("oracle/regress.lsrk").read_text(),run)
    gpu,flags,samples=fixtures.reference(ref,work,run)
    assert samples==Path("oracle/samples.lsrk").read_text()
    section["samples"]=arms.replay(work/"sample_tests.lsrk",fixture.read_text()+samples,run)
    section["sessions"]=arms.replay(work/"sessions.lsrk",fixture.read_text()+Path("oracle/session_tests.lsrk").read_text()+Path("oracle/overflow.lsrk").read_text(),run)
    generated.prepare(ref,work,abi)
    shutil.copyfile("oracle/diagnostics.rs",work/"diagnostics.rs")
    run("rustc","--edition=2024","-Awarnings","-Coverflow-checks=yes",work/"diagnostics.rs","-o",work/"diagnostics")
    errors=run(work/"diagnostics")
    assert errors==Path("oracle/diagnostics.lsrk").read_text()
    section["admit"]=arms.replay(work/"api.lsrk",join()+pages+Path("oracle/rows.lsrk").read_text()+Path("oracle/pages.lsrk").read_text()+Path("admit.lsrk").read_text()+Path("oracle/api.lsrk").read_text()+errors,run)
    section["stream"]=arms.replay(work/"stream_test.lsrk",raw+Path("oracle/stream.lsrk").read_text()+Path("oracle/stream_regress.lsrk").read_text(),run)
    extra=Path("oracle/chunk_tests.lsrk").read_text()+Path("oracle/wire_pages.lsrk").read_text()
    section["paging"]=arms.replay(work/"extra.lsrk",fixture.read_text()+extra,run)
    section["scripts"]=traces.check(work,run)
    section["mutations"]={name:faults.suite(work,run,name) for name in ("judge","fixture")}
    env["GM_ABI"]=str(abi/"measure.rs")
    shutil.copyfile("oracle/fuzz.rs",work/"fuzz.rs")
    run("rustc","--edition=2024","-Awarnings","-O",work/"fuzz.rs","-Lnative="+str(abi),"-lstatic=measure","-o",work/"fuzz")
    section["generated"]=generated.trials(ref,work,abi,run,1000000)
    run("rustc","-Awarnings","-O","--edition=2024","oracle/page_limit.rs","-Lnative="+str(abi),"-lstatic=measure","-o",work/"page_limit")
    section["page_limit"]=run(work/"page_limit").strip()
    assert int(section["page_limit"].split()[0])>2**32
    shutil.copyfile("oracle/retained.rs",work/"retained.rs")
    run("rustc","-Awarnings","-O","--edition=2024",work/"retained.rs","-Lnative="+str(abi),"-lstatic=measure","-o",work/"retained")
    rows,decimal,kept=map(int,run(work/"retained").split())
    assert rows>=2**32 and decimal>2**32 and 0<kept<64
    section["retained"]=dict(evidence_bytes=rows,decimal_bytes=decimal,compact_bytes=kept)
    section["random_records"]=int(run(work/"fuzz"))
    assert section["random_records"]==1000000
    run("rustc",*flags,"-O","oracle/wire.rs",*link,"-o",work/"wire")
    a,b=map(int,run(work/"wire").split())
    assert a+b==1000000
    section["random_frames"]=dict(accepted=a,rejected=b,decoders=["gm_decode_quad","gm_wire_page"])
    section=report["rung3"]={}
    section["stock_consumers"]=fixtures.consumers(gpu,link,run,False)
    section["stock_examples"]=fixtures.examples(gpu,link,run,False)
    section["device_traces"]=fixtures.device(gpu,flags,link,work,run)
    section["adapter_samples"]=report["rung2"]["samples"]["tests"]
    section["adapter_consumers"]=fixtures.consumers(gpu,link,run,True)
    assert section["stock_consumers"]==section["adapter_consumers"]
    section["adapter_examples"]=fixtures.examples(gpu,link,run,True)
    assert section["stock_examples"]==section["adapter_examples"]
    section["integration"]=integration.integrate(ref,work,abi,run)
    section["adapter_bypass_failures"]=integration.bypass(ref,work,abi,run)
    judge_flags=["-Coverflow-checks=yes","--cfg","gm_checked","-Lnative="+str(abi),"-lstatic=measure"]
    section["entry_controls"]=[
        controls.checker(ref,work,abi,["--edition=2024","-Awarnings"],judge_flags,run,False),
        controls.checker(ref,work,abi,flags,link,run,True)]
    section=report["wasm32"]={}
    wasm=work/"measure.wasm"
    run(laser,"build",test,"--target=wasm32","--release","--lean","-o",wasm)
    section["tests"]=int(run("node","oracle/wasm.js",wasm).split()[-1])
    assert section["tests"]==t["passed"]
    for name,key in [("sample_tests","samples"),("sessions","sessions"),("wide_test","wide"),("edges","boundaries"),("traces","scripts"),("api","admit"),("extra","paging"),("stream_test","stream")]:
        wasm=work/(name+".wasm")
        run(laser,"build",work/(name+".lsrk"),"--target=wasm32","--release","--lean","--wasm-ld-arg=-zstack-size=4194304","-o",wasm)
        section[name]=int(run("node","oracle/wasm.js",wasm).split()[-1])
        assert section[name]==report["rung2"][key]["tests"]
    section=report["rung2"]
    records()
    save(report)
def save(report):
    data=report["rung2"]
    data["total_tests"]=data["tests"]+sum(data[key]["tests"] for key in ("samples","sessions","wide","boundaries","scripts","frames","reports","admit","paging","stream"))
    data["mutation_refusals"]=1+sum(map(len,data["mutations"].values()))
    data["sample_provenance"]=provenance.verify(report["compiler_pin"])
    data["sweep"]={"command":"./check.sh sweep","seed":17,"max_per_file":40,"jobs":2,"legacy_per_file":3,"initial_log":"oracle/kmutate.tsv","equivalent":"mutation-survivors.tsv"}
    for key in ("stock_examples","adapter_examples"):
        observed=report["rung3"][key].get("bake_measurements",{})
        if observed.get("exit"):
            print(key,observed,flush=True)
    text=json.dumps(report,indent=2)+"\n"
    pending=Path(tmp.name)/"evidence.json"
    pending.write_text(text)
    pending.replace(work/"evidence.json")
    print("Evidence written to",work/"evidence.json")
main()
