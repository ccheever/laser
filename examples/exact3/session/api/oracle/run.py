"""Rebuild the library from K alone, harvest the pin in a scratch workspace."""
from concurrent.futures import ThreadPoolExecutor
import fcntl, hashlib, json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path
from observe import observe, track, negative, entry_checks
from basecheck import check_base
from replay import checked_report, test_command

here = Path.cwd()
api = here.name == "api"
rel = "session/api" if api else "session/host/engine"
package = "exact-" + rel.replace("/", "-")
dep = "exact-session-host-engine" if api else "exact-session-host-conformance"
target = Path(os.environ["CARGO_TARGET_DIR"]).absolute()
assert sys.argv[1:] in ([], ["build"], ["bench"])
work = target / package
work.mkdir(parents=True, exist_ok=True)
lock = (target / "session-port.lock").open("w")
fcntl.flock(lock, fcntl.LOCK_EX)
workspace = target / "session-reference"
crate = workspace / rel
laser = os.environ["LASER"]
abi = work / "abi"
src = work / "port.lsrk"
os.environ.update(TMPDIR=str(target.parent), K_ABI=str(abi))
pin = "K_PIN" if os.environ.get("K_PIN") else "LASER_PIN"
compiler = subprocess.check_output(["printenv",pin],text=True).strip()
rustc = subprocess.check_output(["rustc","--version"],text=True).strip()
assert re.fullmatch("[0-9a-f]{40}",compiler) and rustc.startswith("rustc 1.100.1 ")
report = dict(rust_pin=os.environ.get("EXACT3_PIN") or os.environ["RUST_PIN"],
    rustc=rustc, tools=["rustc --version", "printenv "+pin],
    compiler_pin=compiler,
    compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
    host=platform.platform(), package=package)
cargo = ["--offline","--locked","--manifest-path",workspace/"Cargo.toml"]

def run(*args, reject=False):
    cmd = shlex.join(list(map(str,args))).replace(str(target),"$CARGO_TARGET_DIR").replace(laser,"$LASER")
    section.setdefault("commands",[]).append(cmd)
    print(cmd,flush=True)
    p = subprocess.run(args,cwd=workspace if args[0]=="cargo" else here,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    log = Path(args[2]).with_suffix(".log") if reject else work/"last.log"
    log.write_text(p.stdout)
    if p.returncode != int(reject):
        raise RuntimeError(p.stdout[-4000:])
    return p.stdout

def install(src, dest):
    dest.parent.mkdir(exist_ok=True,parents=True)
    if not dest.exists() or dest.read_bytes()!=src.read_bytes():
        shutil.copyfile(src,dest)

def clean():
    os.environ.pop("SESSION_PAIR_ABI", None)
    if not workspace.exists():
        shutil.copytree(tree, workspace, symlinks=True, ignore=shutil.ignore_patterns(".git","target"))
    for part in ["session/api","session/host/engine"]:
        for path in (tree/part/"src").glob("*.rs"):
            install(path, workspace/path.relative_to(tree))
        (workspace/part/"build.rs").unlink(missing_ok=True)
        name=Path(part).name
        for prefix in ("bench_", "vectors_", "probe_"):
            (workspace/part/"examples"/(prefix+name+".rs")).unlink(missing_ok=True)

    for ex in ("generated_api", "generated_engine"):
        (workspace/"session/api/examples"/(ex+".rs")).unlink(missing_ok=True)

def build():
    global section
    section=report["rung1"]={}
    proof=json.loads(run(laser,"verify",src,"--lean","--json"))
    assert proof["ok"] and proof["lean_certify_ok"]
    n=proof["lean_approved_sites"]
    section.update(approved=n,residual=proof["lean_total_sites"]-n)
    if abi.exists(): shutil.rmtree(abi)
    run(laser,"build",src,"--release","--lean","--emit-abi",abi,"--static-lib",abi/"libport.a")

def sha(text):
    return hashlib.sha256(text.encode()).hexdigest()

def generated():
    # Both generators use dependencies of the unmodified API package.
    ex="generated_"+here.name
    install(Path("oracle/generated.rs"),workspace/"session/api/examples"/(ex+".rs"))
    run("cargo","rustc",*cargo,"-p","exact-session-api","--example",ex,"--",
        "-Copt-level=3","-L",abi,"-lstatic=port")
    result=run(target/"debug/examples"/ex)
    stats={key:int(value) for key,value in re.findall(r"(\w+)=(\d+)",result)}
    print("Generated",stats,flush=True)
    assert stats["cases"]>=1_000_000 and min(stats.values())>0
    assert stats["preserved"]==stats["cases"]
    assert stats["visits"]==stats["cases"]
    section["generated"]=stats
    section["generator_sha256"]=sha(Path("oracle/generated.rs").read_text())

def probe(installed):
    ex="probe_"+here.name
    dest=work/"probe"
    if dest.exists():
        shutil.rmtree(dest)
    os.environ["SESSION_PROBE_DIR"]=str(dest)
    install(Path("oracle/probe.rs"),crate/"examples"/(ex+".rs"))
    run("cargo","build",*cargo,"-p",package,"--example",ex)
    exe=target/"debug/examples"/ex
    if installed:
        track(calls,"probe")
        controls["probe"]=[exe]
    result=run(exe)
    assert result.strip()
    entries=entry_checks(exe,installed,work,run,section)
    # No per-call disk instrumentation in the generated comparison.
    os.environ.pop("SESSION_HITS",None)
    sweep=int(run(exe,"number_sweep"))
    assert sweep>=1_000_000
    section["number_sweep"]=dict(sent=sweep,received=sweep)
    entries["number_sweep"]=section["number_sweep"]
    refusals=int(run(exe,"delivery_errors"))
    assert refusals>=1_000_000
    section["delivery_errors"]=refusals
    entries["delivery_errors"]=refusals
    result+=json.dumps(entries,sort_keys=True)+"\n"
    section["probe_lines"]=len(result.splitlines())
    section["probe_sha256"]=sha(result)
    return result

def test():
    global section
    section=report["rung2"]={}
    ex="vectors_"+here.name
    install(Path("oracle/vectors.rs"),crate/f"examples/{ex}.rs")
    run("cargo","build",*cargo,"-p",package,"--example",ex)
    vectors=run(target/"debug/examples"/ex)+Path("oracle/private.lsrk").read_text()
    (work/"vectors.lsrk").write_text(vectors)
    corpus = Path("oracle/vectors.lsrk").read_text()
    assert vectors.removesuffix(Path("oracle/private.lsrk").read_text()).rstrip()==corpus.rstrip(), "Rust oracle drift"
    section["corpus_sha256"]=sha(corpus)
    section["vectors_sha256"]=sha(vectors)
    section["vectors"]=vectors.count("pub fn test_")
    section["private_tests"]=Path("oracle/private.lsrk").read_text().count("pub fn test_")
    test=work/"test.lsrk"
    test.write_text(raw+vectors)
    verdict=checked_report(test,run(*test_command(laser,test)),section["vectors"])
    section["test_report_version"]=verdict["test_report_version"]
    section.update(tests=verdict["passed"],arms=verdict["arms"],rejected=[])
    expected_probe=probe(False)
    generated()
    differential=section
    integrate()
    integrated_vectors()
    actual=probe(True)
    assert expected_probe==actual,(expected_probe,actual)
    recovery=Path(os.environ.pop("SESSION_RECOVERY"))
    section["original_frame_recovered"]=recovery.exists()
    assert not section["original_frame_recovered"], ("Rust recovered a refused K record",recovery)
    # Use the smaller installed harnesses before whole Cargo suites.
    order=["vectors","probe",package,dep]
    negative(calls,section,{k:controls[k] for k in order if k in controls},workspace)
    section=differential
    # Mutants and wasm use only package-local outputs. Release the Rust workspace.
    clean()
    fcntl.flock(lock, fcntl.LOCK_UN)
    def check_fault(item):
        index,line=item
        old,new,*occurrence=line.split("\t")
        assert occurrence in ([],["last"])
        # The second empty-digest guard and the hex digit range also
        # occur earlier in the join. Keep each mutation at its own site.
        before,match,after=raw.rpartition(old) if occurrence else raw.partition(old)
        assert match and (not occurrence or old in before),old
        mutant=work/f"mutant_{index:02}.lsrk"
        mutant.write_text(before+new+after+vectors)
        output=run(*test_command(laser,mutant),reject=True)
        result=checked_report(mutant,output,section["vectors"],mutant=True)
        return [old,new,result["failed"],*occurrence]
    faults=Path("oracle/mutations.tsv").read_text().splitlines()
    jobs=int(os.environ.get("SESSION_MUTATION_JOBS","1"))
    assert jobs in (1,2)
    with ThreadPoolExecutor(max_workers=jobs) as pool:
        section["rejected"]=list(pool.map(check_fault,enumerate(faults)))
    # Command starts can race. Keep the same order as the mutation table.
    commands=section["commands"]
    commands[-len(faults):]=sorted(commands[-len(faults):])
    section["mutation_jobs"]=jobs
    section=report["wasm32"]={}
    wasm=work/"port.wasm"
    run(laser,"build",test,"--target=wasm32","--lean","--release","-o",wasm)
    count=int(run("node","oracle/wasm.js",wasm).split()[-1])
    assert count==verdict["passed"]
    section.update(passed=count)

report["base_snapshot"]=check_base(here)
raw="".join(re.sub(r"(?m)^from .*\n","",Path(f).read_text())+"\n" for f in Path("order").read_text().splitlines())
names=re.findall(r"(?m)^(?:pub )?(?:fn|const|record|sum|owner) +([A-Za-z_][A-Za-z_0-9]*)",raw)
assert len(names)==len(set(names)), "duplicate declaration"
src.write_text(raw)
report["source_sha256"]=sha(raw)
def bench():
    global section
    section={}
    ex="bench_"+here.name
    install(Path("oracle/bench.rs"),crate/f"examples/{ex}.rs")
    run("cargo","rustc",*cargo,"-p",package,"--example",ex,
        "--config",'profile.dev.package.exact-session-api.opt-level=3',
        "--config",'profile.dev.package.exact-session-host.opt-level=3',
        "--config",'profile.dev.package.exact-model.opt-level=3',
        "--","-Copt-level=3","-L",abi,"-lstatic=port")
    exe=target/"debug/examples"/ex
    samples=run(exe)
    print(samples,end="")
    (work/"bench.csv").write_text(samples)
    for side in ["rust","k"]:
        if sys.platform=="darwin":
            output=run("time","-l",exe,side)
            rss=int(re.search(r"(\d+)\s+maximum resident set size",output)[1])//1024
        else:
            output=run("time","-f","max_rss_kib=%M",exe,side)
            rss=int(re.search(r"max_rss_kib=(\d+)",output)[1])
        print(side,"max_rss_kib="+str(rss))

def integrated_vectors():
    ex="vectors_api"
    run("cargo","build",*cargo,"-p",package,"--example",ex)
    track(calls,"vectors")
    controls["vectors"]=[target/"debug/examples"/ex]
    replayed=run(*controls["vectors"])
    expected=(work/"vectors.lsrk").read_text()
    assert replayed+Path("oracle/private.lsrk").read_text()==expected, "adapter changed oracle answers"
    section["matching_oracle_answers"]=replayed.count("pub fn test_")
    print("Matching oracle answers",section["matching_oracle_answers"])

def integrate():
    global section,calls,controls
    section=report["rung3"]={}
    run("python3","-B","oracle/adapter/prepare.py",crate)
    install(Path("oracle/adapter/build.rs"),crate/"build.rs")
    calls=observe(abi,crate,work)
    controls={}
    for p in (package,dep):
        track(calls,p)
        controls[p]=["cargo","test",*cargo,"-p",p]
        output=run(*controls[p])
        counts=re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored",output)
        assert counts, output[-1500:]
        section[p]=dict(passed=sum(int(i) for i,_ in counts),ignored=sum(int(i) for _,i in counts))
        assert section[p]["passed"]>0
        print(p,section[p])

build()
if sys.argv[1:]==["build"]:
    (work/"build.json").write_text(json.dumps(report,indent=2)+"\n")
    sys.exit(0)
tree=Path(os.environ["RUST_TREE"]).absolute()
assert tree.is_dir() and tree!=workspace
clean()
try:
    if sys.argv[1:]==["bench"]:
        bench()
    else:
        test()
        (work/"evidence.json").write_text(json.dumps(report,indent=2)+"\n")
finally:
    fcntl.flock(lock, fcntl.LOCK_EX)
    clean()
