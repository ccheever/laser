"""Build the portable library independently. Run the pinned Rust closure in scratch."""
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys, tempfile
from pathlib import Path as P

mode = sys.argv[1:]
env = os.environ
target = P(env["CARGO_TARGET_DIR"]).resolve()
work = target/"oauth-check"
work.mkdir(parents=True, exist_ok=True)
env["TMPDIR"] = str(work)
if mode == ["replay"]:
    tmp = tempfile.TemporaryDirectory(dir=work)
    work = P(tmp.name)
laser = env["LASER"]
abi = work/"abi"
env["K_ABI"] = str(abi)
src = work/"oauth.lsrk"
# Import whole private declarations, keeping the shared snapshots unchanged.
# OAuth does not use grants' origin-policy parser or its second SHA engine.
imports = {
    "vendor/grants/origin.lsrk": {"gr_ipv6_text","gr_ipv4_url","gr_puny_digit","gr_label_ascii",
                                  "gr_domain","gr_host_bytes","gr_puny_payload"},
    "vendor/grants/sha256.lsrk": {"gr_HEX"},
    "vendor/grants/codec.lsrk": {"gr_number","gr_utf8_put"},
}
def module(f):
    text=P(f).read_text()
    if f in imports:
        parts=re.split(r"(?m)(?=^(?:pub )?(?:fn|const) )",text)
        defs={m[1]:part for part in parts if (m:=re.match(r"(?:pub )?(?:fn|const) (\w+)",part))}
        text="".join(defs[name] for name in sorted(imports[f]))
    return re.sub(r"(?m)^from .*\n", "", text).replace("\t","  ")+"\n"

raw = "".join(module(f) for f in P("order").read_text().split())
names=re.findall(r"(?m)^(?:pub )?(?:fn|const|sum|owner|record) (\w+)", raw)
assert len(names)==len(set(names)), "duplicate joined declaration"
src.write_text(raw)
report = dict(host=platform.platform(), compiler_pin=env.get("LASER_PIN") or env.get("K_PIN"),
              source_sha256=hashlib.sha256(raw.encode()).hexdigest())
def stage(name):
    global section
    section = report[name] = {"commands":[]}
def run(*args, reject=False, cwd=None):
    cmd = shlex.join(list(map(str,args))).replace(laser,"$LASER").replace(str(target),"$CARGO_TARGET_DIR")
    section["commands"].append(cmd)
    print(cmd, flush=True)
    p = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/"last.log").write_text(p.stdout)
    if bool(p.returncode) != reject:
        raise RuntimeError(p.stdout[-3500:])
    return p.stdout

def provenance():
    files=json.loads(P("oracle/vendor.json").read_text())
    assert set(files)=={str(path) for path in P("vendor").rglob("*.lsrk")}
    snapshots=P("../../base/snapshot")
    published=sorted(path for path in snapshots.glob("[0-9][0-9][0-9]") if path.is_dir())
    for name,entry in files.items():
        path=P(name)
        data=path.read_bytes()
        assert hashlib.sha256(data).hexdigest()==entry["sha256"],name
        if name.startswith("vendor/base/"):
            if snapshots.exists():
                assert published and (published[-1]/path.name).read_bytes()==data,name
                entry["origin"]=str((published[-1]/path.name).relative_to("../.."))
            print(name,"matches",entry["origin"],"by bytes" if published else "by pinned SHA-256",flush=True)
    report["vendor"]=files

def build():
    stage("rung1")
    provenance()
    if not mode:
        pin=report["compiler_pin"]
        assert pin and re.fullmatch("[0-9a-f]{40}",pin), "source the pinned compiler environment"
        # The installed compiler and the checkout can advance separately.
        # Record the executable actually invoked, including in shallow clones.
        assert not env.get("K_PIN") or pin==env["K_PIN"], "conflicting compiler pins"
        report["compiler_sha256"]=hashlib.sha256(P(shutil.which(laser)).read_bytes()).hexdigest()
    r=json.loads(run(laser,"verify",src,"--lean","--json"))
    assert r["ok"] and r["lean_certify_ok"]
    n=r["lean_approved_sites"]
    section.update(approved=n,residual=r["lean_total_sites"]-n)
    if abi.exists(): shutil.rmtree(abi)
    run(laser,"build",src,"--lean","--release","--emit-abi",abi,"--static-lib",abi/"libport.a")

def workspace():
    rust=P(env["RUST_TREE"]).resolve()
    report["rust_pin"]=env.get("EXACT3_PIN") or subprocess.check_output(["git","rev-parse","HEAD"],cwd=rust,text=True).strip()
    report["rustc"]=run("rustc","--version").strip()
    from platform_cases import excluded
    report["file_store_tests"]=excluded(rust)
    # Keep only the five reachable path packages. Check all locked registry versions.
    pins=(rust/"Cargo.lock").read_text()
    lock=P("oracle/Cargo.lock").read_text()
    for block in lock.split("[[package]]")[1:]:
        if "source =" in block:
            assert block.split("dependencies =")[0].strip() in pins
    for part in ["auth/oauth","auth/test-idp","apple/auth","secrets","grants"]:
        if (ws/part).exists(): shutil.rmtree(ws/part)
        shutil.copytree(rust/part,ws/part)
    shutil.copyfile("oracle/Cargo.toml.in",ws/"Cargo.toml")
    shutil.copyfile("oracle/Cargo.lock",ws/"Cargo.lock")
    (crate/"examples").mkdir(exist_ok=True)

def vectors():
    return (P("oracle/review.lsrk").read_text()+P("oracle/window_tests.lsrk").read_text()+P("oracle/buffer_tests.lsrk").read_text()+P("oracle/sweep_cases.lsrk").read_text()+P("oracle/audit.lsrk").read_text()+P("oracle/boundaries.lsrk").read_text()+P("oracle/edges.lsrk").read_text()+P("oracle/vectors.lsrk").read_text()+P("oracle/private.lsrk").read_text()+P("oracle/trace_host.lsrk").read_text()+P("oracle/traces.lsrk").read_text()).replace("\t","  ")

def verify_entry(report,path,expected):
    # A deadline invalidates the whole entry. Only completed assertions
    # count, for healthy runs as well as deliberately changed programs.
    assert report["test_report_version"]==2 and report["entry_errors"]==0
    entry,=report["entries"]
    assert entry["path"]==str(path) and entry["status"]=="complete" and entry["error"] is None
    assert not report["fuel_exhausted"] and not entry["fuel_exhausted"]
    assert sorted(t["name"] for t in entry["tests"])==expected
    for state in ("passed","failed"):
        assert sum(t["status"]==state for t in entry["tests"])==report[state]
    assert report["passed"]+report["failed"]==len(expected)
    assert report["ok"]==(report["failed"]==0)
    assert set(report["arms"])=={"native-o3","native-asan-ubsan","pilot"}

def test():
    stage("rung2")
    for f in P("oracle").glob("*.rs"): shutil.copyfile(f,crate/"examples"/f.name)
    shutil.copyfile("repro/file_store.rs",crate/"examples/file_store.rs")
    section["file_store_probe"]=run("cargo","run",*cargo,"--quiet","--example","file_store",cwd=ws).strip()
    oracle = run("cargo","run",*cargo,"--quiet","--example","vectors",cwd=ws)
    (work/"vectors.lsrk").write_text(oracle)
    assert oracle == P("oracle/vectors.lsrk").read_text(), "Rust oracle changed"
    section.update(oracle=oracle.count("pub fn test_"),sha256=hashlib.sha256(oracle.encode()).hexdigest())
    edges=run("cargo","run",*cargo,"--quiet","--example","edges",cwd=ws)
    assert edges==P("oracle/edges.lsrk").read_text()
    section["validation_order"]=edges.count("pub fn test_")
    audit=run("cargo","run",*cargo,"--quiet","--example","audit",cwd=ws)
    assert audit==P("oracle/audit.lsrk").read_text()
    section["audit"]=audit.count("pub fn test_")
    review=run("cargo","run",*cargo,"--quiet","--example","review",cwd=ws)
    assert review==P("oracle/review.lsrk").read_text()
    section["review"]=review.count("pub fn test_")
    traces=run("cargo","run",*cargo,"--quiet","--example","traces",cwd=ws)
    assert traces==P("oracle/traces.lsrk").read_text()
    section["traces"]=traces.count("pub fn test_")
    section["trace_sha256"]=hashlib.sha256(traces.encode()).hexdigest()
    section["boundaries"]=P("oracle/boundaries.lsrk").read_text().count("pub fn test_")
    section["windows"]=P("oracle/window_tests.lsrk").read_text().count("pub fn test_")
    section["buffers"]=P("oracle/buffer_tests.lsrk").read_text().count("pub fn test_")
    section["sweep_cases"]=P("oracle/sweep_cases.lsrk").read_text().count("pub fn test_")
    section["private"]=P("oracle/private.lsrk").read_text().count("pub fn test_")
    tests=work/"cases.lsrk"
    tests.write_text(raw+vectors())
    result=json.loads(run(laser,"test",tests,"--json"))
    expected=sorted(re.findall(r"(?m)^(?:pub )?fn (test_\w+)\(",tests.read_text()))
    verify_entry(result,tests,expected)
    section["test_report_version"]=result["test_report_version"]
    section["completed_tests"]=expected
    assert result["ok"] and result["passed"]==vectors().count("pub fn test_")>0
    assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    section.update(tests=result["passed"],arms=result["arms"],mutations=[])
    for idx,line in enumerate(P("oracle/mutations.tsv").read_text().splitlines()):
        old,new=line.split("\t")
        assert raw.count(old)==1,old
        path=work/f"seed{idx}.lsrk"
        path.write_text(raw.replace(old,new)+vectors())
        r=json.loads(run(laser,"test",path,"--json",reject=True))
        verify_entry(r,path,expected)
        assert r["failed"]>0
        section["mutations"].append([old,new,r["failed"]])
    stage("grammar")
    run("cargo","rustc",*cargo,"--release","--example","grammar","--","-Lnative="+str(abi),"-lstatic=port",cwd=ws)
    amounts=json.loads(run(target/"release/examples/grammar"))
    assert len(amounts)==7 and min(amounts)>=1000000
    section["compared"]=dict(zip(["token","refusal","callback_scheme","endpoint","record","complete_callback","scopes"],amounts))
    stage("wasm32")
    version=run("clang","-dumpversion").strip().split(".")[0]
    host=re.search(r"(?m)^host: (.+)$",run("rustc","-vV"))[1]
    linker=shutil.which("wasm-ld") or P(run("rustc","--print","sysroot").strip())/"lib/rustlib"/host/"bin/rust-lld"
    for name in ["wasm-ld","wasm-ld-"+version]:
        (work/name).unlink(missing_ok=True)
        (work/name).symlink_to(linker)
    env["PATH"]=str(work)+os.pathsep+env["PATH"]
    wasm=work/"oauth.wasm"
    run(laser,"build",tests,"--target=wasm32","--lean","--release","--wasm-ld-arg","-zstack-size=2097152","-o",wasm)
    section["passed"]=int(run("node","oracle/wasm.js",wasm).split()[-1])
    assert section["passed"]==result["passed"]

def suites(name):
    stage(name)
    counts={}
    for pkg in ["exact-auth-oauth","exact-apple-auth"]:
        flags=["--test-threads=2"]
        if pkg=="exact-apple-auth" and sys.platform=="darwin":
            # Include the upstream hourly Swift harness and seven host mutants.
            env["CLANG_MODULE_CACHE_PATH"]=str(work/"clang-cache")
            env["SWIFT_MODULECACHE_PATH"]=str(work/"swift-cache")
            flags=["--test-threads=1","--include-ignored"]
        log=run("cargo","test","--offline","--locked","-p",pkg,"--no-fail-fast","--",*flags,cwd=ws)
        (work/(name+"-"+pkg+".log")).write_text(log)
        if pkg=="exact-apple-auth" and sys.platform!="darwin":
            counts["swift_not_run"]=["the_swift_host_refuses_a_foreign_redirect_ends_once_and_keeps_one_sheet",
                                     "seeded_swift_host_mutations_are_refused"]
        totals=re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored",log)
        assert totals
        names=sorted(re.findall(r"^test (\S+) \.\.\. ok$",log,re.M))
        counts[pkg]=dict(passed=sum(int(a) for a,b in totals),ignored=sum(int(b) for a,b in totals),cases=names)
        assert len(names)==counts[pkg]["passed"]>0
    review=crate/"tests/review.rs"
    assert not review.exists()
    shutil.copyfile("oracle/review.rs",review)
    try:
        log=run("cargo","test",*cargo,"--test","review",cwd=ws)
        cases=re.findall(r"^test (\S+) \.\.\. ok$",log,re.M)
        assert cases==["reviewer_same_turn_foreign_record"]
        counts["additional_tests"]=cases
    finally:
        review.unlink()
    (crate/"examples").mkdir(exist_ok=True)
    probe=crate/"examples/detached.rs"
    shutil.copyfile("oracle/detached.rs",probe)
    extra=run("cargo","run",*cargo,"--quiet","--example","detached",cwd=ws)
    probe.unlink()
    counts["detached_probe"]=next(line for line in extra.splitlines() if line.startswith("detached: "))
    section.update(counts)
    return counts

def integrate():
    shutil.rmtree(crate/"examples")
    original=suites("reference")
    for f in P("oracle/adapter").glob("*.rs"):
        shutil.copyfile(f,crate/f.name if f.name=="build.rs" else crate/"src"/f.name)
    # The only remaining Rust modules from the reference must be tests.
    for f in (crate/"src").rglob("*.rs"):
        if f.stem!="tests" and "tests" not in f.parts:
            assert f.read_bytes()==(P("oracle/adapter")/f.name).read_bytes()
    assert suites("rung3")==original
    rust=P(env["RUST_TREE"]).resolve()
    tests=[rust/"auth/oauth/src/tests.rs"]
    tests.extend((rust/"auth/oauth/src/tests").rglob("*.rs"))
    tests.extend((rust/"auth/oauth/tests").rglob("*.rs"))
    tests.extend((rust/"apple/auth").rglob("*.rs"))
    paths=sorted(f.relative_to(rust) for f in tests)
    assert paths and all((ws/name).read_bytes()==(rust/name).read_bytes() for name in paths)
    section["unchanged_sources"]=[str(name) for name in paths]
    seen={case.split("::")[-1] for case in original["exact-auth-oauth"]["cases"]}
    for entry in report["file_store_tests"].values():
        entry["not_run"]=[name for name,_,_ in entry["cases"] if name not in seen]
        if sys.platform=="linux": assert not entry["not_run"]
    import bypass
    bypass.check(abi,crate,ws,cargo,run,section)

def bench():
    shutil.copyfile("oracle/bench.rs",crate/"examples/bench.rs")
    run("cargo","rustc",*cargo,"--release","--example","bench","--","-Lnative="+str(abi),"-lstatic=port",cwd=ws)
    with (work/"samples").open("w") as f:
        p=subprocess.Popen([target/"release/examples/bench"],stdout=f)
        _, status, usage=os.wait4(p.pid,0)
        p.returncode=os.waitstatus_to_exitcode(status)
        assert p.returncode==0
    rss=usage.ru_maxrss//(1024 if sys.platform=="darwin" else 1)
    data="workload,iterations,round,rust_ns,k_ns\n"+(work/"samples").read_text()+f"peak_RSS_KiB,{rss}\n"
    print(data)
    (work/"bench.csv").write_text(data)

if __name__=="__main__":
    ws=work/"workspace"
    crate=ws/"auth/oauth"
    cargo=["--offline","--locked","-p","exact-auth-oauth"]
    if mode==["replay"]:
        path=work/"replay.lsrk"
        path.write_text(raw+vectors())
        replay=subprocess.run([laser,"test",path,"--json"],stdout=subprocess.PIPE,text=True)
        print(replay.stdout,end="")
        verify_entry(json.loads(replay.stdout),path,sorted(re.findall(r"(?m)^(?:pub )?fn (test_\w+)\(",path.read_text())))
        sys.exit(replay.returncode)
    if mode not in ([],["build"],["bench"]): sys.exit("usage: ./check.sh [build|bench|replay]")
    try:
        build()
        if mode==["build"]: sys.exit()
        stage("tools")
        workspace()
        if mode==["bench"]: bench()
        else:
            test()
            integrate()
    except Exception as exc:
        section["failure"]=str(exc)
        raise
    finally:
        if not mode:
            evidence=work/"evidence.json"
            evidence.write_text(json.dumps(report,indent=2)+"\n")
            print("Evidence",evidence)
