"""Replay committed K tests, then compare with an isolated Rust workspace."""
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys, tempfile
from pathlib import Path

path = Path("studio/api")
name = path.parts[0]
laser = shutil.which(os.environ["LASER"])
if not laser:
    sys.exit("LASER must name the compiler executable")
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
os.environ["CARGO_TARGET_DIR"] = str(target)
work = target / ("kport-" + name)
work.mkdir(mode=0o700, parents=True, exist_ok=True)
abi = work / "abi"
src = work / (name + ".lsrk")
# Full checkouts use the published snapshot checker and record the newest
# snapshot it matched. Standalone copies (including kmutate) carry the
# byte hashes of snapshot 006, which 007 left unchanged for these files.
def check_base():
    local = Path("vendor/base")
    expected = {line.split()[1]:line.split()[0] for line in Path("oracle/base.sha256").read_text().splitlines()}
    actual = {p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in local.iterdir()}
    if actual != expected:
        sys.exit("vendor/base differs from published snapshot 006")
    checker = next((p/"base/refresh.py" for p in Path.cwd().parents if p.name=="exact3"), None)
    if checker and checker.is_file():
        out=subprocess.run([sys.executable,checker,local],check=True,stdout=subprocess.PIPE,text=True).stdout
        print(out,end="",flush=True)
        # Record the newest published snapshot the checker matched.
        return re.search(r"files match (\d+)",out)[1]
    else:
        for filename in sorted(actual):
            print("vendor/base/"+filename, "006", flush=True)
    return "006"

snapshot = check_base()
raw = "".join(re.sub(r"(?m)^from .*\n", "", Path(f).read_text()).replace("pub record ", "record ") + "\n"
              for f in Path("order").read_text().splitlines())
frozen = Path("oracle/vectors.lsrk").read_text()
private = Path("oracle/private.lsrk").read_text()
mode = sys.argv[1:]
if mode == ["replay"]:
    # kmutate invokes this in independent copies. Never share test files.
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        joined = Path(tmp) / "replay.lsrk"
        cases = frozen + private
        tests = re.findall(r"^pub fn (test_\w+)\(", cases, re.M)
        assert tests and len(set(tests)) == len(tests)
        body = "".join(f"\tif not {fn}(): return {i}\n" for i,fn in enumerate(tests,1))
        joined.write_text(raw + cases + "\npub fn replay() -> u32:\n" + body + "\treturn 0\n")
        answer = subprocess.check_output([laser, "run", joined, "--entry", "replay"], text=True)
        if answer.strip() != "0":
            sys.exit("failed case " + answer.strip())
    sys.exit(0)
src.write_text(raw)
if mode == ["build"]:
    if abi.exists(): shutil.rmtree(abi)
    subprocess.run([laser, "build", src, "--target=native64", "--release", "--lean",
                    "--emit-abi", abi, "--static-lib", abi/"libport.a"], check=True)
    sys.exit(0)
if mode not in ([], ["bench"]):
    sys.exit("usage: ./check.sh [build|replay|bench]")
rust = Path(os.environ["RUST_TREE"]).resolve()
reference = rust / path
package = re.search(r'name = "([^"]+)"', (reference/"Cargo.toml").read_text())[1]
scratch = tempfile.TemporaryDirectory(dir=work)
os.environ["TMPDIR"] = scratch.name
workspace = Path(scratch.name) / "workspace"
original = rust / "gpu" if name == "gpu" else rust
shutil.copytree(original, workspace, symlinks=True,
                ignore=shutil.ignore_patterns(".git", "target"))
crate = workspace / (path.relative_to("gpu") if name == "gpu" else path)
harness=workspace/"session/api"
os.environ.update(K_ABI=str(abi), K_WORK=str(work), K_REFERENCE=str(reference))
report = dict(base_snapshot=snapshot, host=platform.platform(), package=package)
section = report["tools"] = {}
cargo = ["--manifest-path", crate/"Cargo.toml", "--offline", "--locked"]
def run(*args, reject=False):
    cmd = shlex.join(list(map(str,args))).replace(laser,"$LASER")
    for directory, label in [(workspace,"$WORKSPACE"), (target,"$CARGO_TARGET_DIR"), (rust,"$RUST_TREE")]:
        cmd = cmd.replace(str(directory),label)
    section.setdefault("commands",[]).append(cmd)
    print(cmd, flush=True)
    p = subprocess.run(args,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/"last.log").write_text(p.stdout)
    if bool(p.returncode) != reject:
        raise RuntimeError(p.stdout[-4000:])
    return p.stdout

def install(src, dest):
    dest.parent.mkdir(exist_ok=True,parents=True)
    if not dest.exists() or dest.read_bytes()!=src.read_bytes():
        shutil.copyfile(src,dest)

def tools():
    report["rustc"] = run("rustc","--version").strip()
    report["compiler_pin"] = os.environ.get("K_PIN") or os.environ["LASER_PIN"]
    report["compiler_sha256"] = hashlib.sha256(Path(laser).read_bytes()).hexdigest()
    if (rust/".git").exists():
        report["rust_pin"] = run("git","-C",rust,"rev-parse","HEAD").strip()
    else:
        report["rust_pin"] = os.environ["EXACT3_PIN"]
    # Clang on some systems requests a versioned Wasm linker.
    version = run("clang","-dumpversion").strip().split(".")[0]
    host = re.search(r"(?m)^host: (.+)$",run("rustc","-vV"))[1]
    rustbin = Path(run("rustc","--print","sysroot").strip())/"lib/rustlib"/host/"bin"
    linker = shutil.which("wasm-ld") or rustbin/"rust-lld"
    if Path(linker).exists():
        for binary in ("wasm-ld", "wasm-ld-"+version):
            (Path(scratch.name)/binary).symlink_to(linker)
        os.environ["PATH"] = scratch.name + os.pathsep + os.environ["PATH"]

def build():
    if abi.exists(): shutil.rmtree(abi)
    run(laser,"build",src,"--target=native64","--release","--lean","--emit-abi",abi,"--static-lib",abi/"libport.a")

def sha(text):
    return hashlib.sha256(text.encode()).hexdigest()

def test():
    global section
    section = report["rung2"] = {}
    ex = "vectors_"+name
    install(Path("oracle/vectors.rs"),harness/f"examples/{ex}.rs")
    run("cargo","build",*cargo,"-p","exact-session-api","--example",ex)
    vectors = run(Path(os.environ["CARGO_TARGET_DIR"])/"debug/examples"/ex)
    (work/"vectors.lsrk").write_text(vectors)
    if vectors != frozen:
        raise RuntimeError(f"Rust vectors differ from committed oracle. Inspect {work/'vectors.lsrk'}")
    section["oracle_cases"]=vectors.count("pub fn test_")
    section["private_cases"]=private.count("pub fn test_")
    section["oracle_sha256"]=sha(vectors)
    vectors+=private
    section["vectors_sha256"]=sha(vectors)
    section["vectors"]=vectors.count("pub fn test_")
    test = work/"test.lsrk"
    test.write_text(raw+vectors)
    verdict=json.loads(run(laser,"test",test,"--json"))
    assert verdict["ok"] and verdict["passed"]==section["vectors"]>0
    assert set(verdict["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    section.update(tests=verdict["passed"],arms=verdict["arms"],rejected=[])
    for line in Path("oracle/mutations.tsv").read_text().splitlines():
        old,new=line.split("\t")
        assert old in raw,old
        mutant=work/"mutant.lsrk"
        mutant.write_text(raw.replace(old,new,1)+vectors)
        result=json.loads(run(laser,"test",mutant,"--json",reject=True))
        assert result["failed"]
        section["rejected"].append([old,new,result["failed"]])
    section=report["rung1"]={}
    proof=json.loads(run(laser,"verify",src,"--target=native64","--lean","--json"))
    assert proof["ok"] and proof["lean_certify_ok"]
    n=proof["lean_approved_sites"]
    section.update(approved=n,residual=proof["lean_total_sites"]-n)
    build()
    section=report["wasm32"]={}
    wasm=work/"port.wasm"
    run(laser,"build",test,"--target=wasm32","--lean","--release","-o",wasm)
    count=int(run("node","oracle/wasm.js",wasm).split()[-1])
    assert count==verdict["passed"]
    section.update(passed=count)

report["source_sha256"]=sha(raw)
def rust_tests(pkg):
    result=run("cargo","test",*cargo,"-p",pkg,"--no-fail-fast","--","--test-threads=1")
    counts=re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored",result)
    assert counts
    section[pkg]=dict(passed=sum(int(a) for a,b in counts),ignored=sum(int(b) for a,b in counts))

def adapter():
    install(Path("oracle/adapter/build.rs"),crate/"build.rs")
    install(Path("oracle/adapter/lib.rs"),crate/"src/lib.rs")

def bench():
    global section
    section={}
    build()
    ex="bench_"+name
    install(Path("oracle/bench.rs"),harness/f"examples/{ex}.rs")
    run("cargo","rustc",*cargo,"-p","exact-session-api","--release","--example",ex,"--","-Lnative="+str(abi),"-lstatic=port")
    # wait4 reports bytes on macOS and KiB on Linux. Measure just the paired binary.
    with (work/"samples").open("w") as output:
        proc = subprocess.Popen([target/"release/examples"/ex], stdout=output)
        _, status, usage = os.wait4(proc.pid,0)
        proc.returncode = os.waitstatus_to_exitcode(status)
        if proc.returncode: raise RuntimeError("benchmark failed")
    rss = usage.ru_maxrss // (1024 if sys.platform=="darwin" else 1)
    result=(work/"samples").read_text()+f"peak_RSS_KiB,{rss}\n"
    print(result)
    (work/"bench.csv").write_text("workload,iterations,round,rust_ns,k_ns\n"+result)


def differential():
    global section
    section=report["generated"]={"seed":20261215}
    ex="compare_"+name
    install(Path("oracle/compare.rs"),harness/f"examples/{ex}.rs")
    run("cargo","rustc",*cargo,"-p","exact-session-api","--release","--example",ex,"--","-Lnative="+str(abi),"-lstatic=port")
    result=run(target/"release/examples"/ex)
    rows={}
    depths={}
    for line in result.splitlines():
        kind,key,*values=line.split()
        if kind=="type":
            total,accepted,projected=map(int,values)
            assert total>=1_000_000 and 0<accepted<total
            rows[key]=dict(documents=total,accepted=accepted,projected=projected)
        elif kind=="depth":
            depths[key]=int(values[0])
    assert set(map(int,rows))==set(range(10,18))|set(range(30,37))
    assert "40000" in depths
    section.update(types=rows,depth_ns=depths,documents=sum(row["documents"] for row in rows.values()))

def main():
    global section
    tools()
    if mode == ["bench"]:
        bench()
        return
    try:
        test()
        differential()
        section=report["rung3"]={}
        integrate()
    except Exception as exc:
        section["failure"]=str(exc)
        raise
    finally:
        (work/"evidence.json").write_text(json.dumps(report,indent=2)+"\n")
        print(work/"evidence.json")

def integrate():
    adapter()
    # Use the workspace's already locked JSON version for Rust field conversion.
    with (crate/"Cargo.toml").open("a") as manifest:
        manifest.write('\nserde_json = { version = "1", features = ["raw_value"] }\n')
    lock=workspace/"Cargo.lock"
    anchor='name = "exact-studio-api"'
    prefix,suffix=lock.read_text().split(anchor)
    lock.write_text(prefix+anchor+suffix.replace(' "serde",',' "serde",\n "serde_json",',1))
    run("rustc","--edition=2021","oracle/adapter/bounds.rs","-L",abi,"-lstatic=port","-o",work/"bounds")
    source=crate/"src/lib.rs"
    with source.open("a") as lib:
        lib.write("\n"+run(work/"bounds"))
    install(Path("oracle/adapter/client.rs"),harness/"examples/studio_client.rs")
    (harness/"examples/compare_studio.rs").unlink(missing_ok=True)
    rust_tests(package)
    rust_tests("exact-session-api")
    client=run("cargo","run",*cargo,"-p","exact-session-api","--example","studio_client")
    section["dependent_roundtrips"]=client.splitlines().count("roundtrip passed")
    section["document_checks"]=client.splitlines().count("document passed")
    assert section["dependent_roundtrips"] and section["document_checks"]
    # Rerun the full oracle over the public adapter.
    run("cargo","build",*cargo,"-p","exact-session-api","--example","vectors_studio")
    replay=run(Path(os.environ["CARGO_TARGET_DIR"])/"debug/examples/vectors_studio")
    assert sha(replay)==report["rung2"]["oracle_sha256"]
    section["identical_vectors"]=replay.count("pub fn test_")
    # Deliberately return positional input instead of asking K for JSON.
    # Require a runtime assertion, not a build failure, to reject this.
    original_source=source.read_text()
    body=original_source.index("{",original_source.index("fn document("))+1
    bypass="\n    return Ok(String::from_utf8(bytes.to_vec()).unwrap());\n"
    source.write_text(original_source[:body]+bypass+original_source[body:])
    try:
        rejected=run("cargo","run",*cargo,"-p","exact-session-api","--example","studio_client",reject=True)
        assert "panicked at" in rejected and "K document projection" in rejected
        # Serialize without K's events: replay a null instead of asking K.
        body=original_source.index("{",original_source.index("fn events("))+1
        source.write_text(original_source[:body]+"\n    return Ok(vec![7]);\n"+original_source[body:])
        rejected=run("cargo","run",*cargo,"-p","exact-session-api","--example","studio_client",reject=True)
        assert "panicked at" in rejected and "K document projection" in rejected
        section["bypass_rejected"]=["document","events"]
    finally:
        source.write_text(original_source)

main()
