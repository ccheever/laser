"""Replay committed K tests, then compare with an isolated Rust workspace."""
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys, tempfile
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

path = Path("auth/test-idp")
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
raw = re.sub(r"(?m)^(  )+", lambda m: "\t"*(len(m[0])//2), raw)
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
    log=(Path(args[2]).stem+".log") if reject and args[0]==laser else "last.log"
    (work/log).write_text(p.stdout)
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
    install(Path("oracle/vectors.rs"),crate/f"examples/{ex}.rs")
    run("cargo","build",*cargo,"--bin","exact-auth-idp","--example",ex)
    vectors = run(Path(os.environ["CARGO_TARGET_DIR"])/"debug/examples"/ex)
    section["provider_requests"]=vectors.count("if id_respond(")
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
    # The direct-call traces fill multi-megabyte workspaces in the Pilot too.
    verdict=json.loads(run(laser,"test",test,"--json","--pilot-fuel","400000000"))
    assert not verdict.get("fuel_exhausted"),verdict
    assert verdict["ok"] and verdict["passed"]==section["vectors"]>0
    assert set(verdict["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    section.update(tests=verdict["passed"],arms=verdict["arms"],rejected=[])
    def seed(item):
        index,line=item
        old,new=line.split("\t")
        assert raw.count(old)==1,old
        mutant=work/f"mutant_{index:02}.lsrk"
        # For each isolated seed, run its relevant vectors against the same
        # production functions. Skip unrelated test functions on mutation runs.
        prefix = None
        if old in Path("cli.lsrk").read_text(): prefix="cli"
        if old in Path("wire.lsrk").read_text(): prefix="read|write|short"
        if old in Path("service.lsrk").read_text(): prefix="hold|shutdown"
        if old.startswith("p<end and n<8"): prefix="deadline"
        selected=vectors
        source=raw
        if prefix:
            selected="".join(x for x in re.split(r"(?=pub fn test_)",vectors) if re.match("pub fn test_id_("+prefix+")",x))
            if prefix=="cli": source=raw[:raw.index("// Percent decoding")]+Path("cli.lsrk").read_text()
            if prefix=="hold|shutdown": source=raw[:raw.index("// Percent decoding")]+Path("service.lsrk").read_text()
        mutant.write_text(source.replace(old,new,1)+selected)
        result=json.loads(run(laser,"test",mutant,"--json",reject=True))
        assert result["failed"]
        return [old,new,result["failed"]]
    # Isolated source and log files let two full three-arm checks run together.
    lines=Path("oracle/mutations.tsv").read_text().splitlines()
    start=len(section["commands"])
    with ThreadPoolExecutor(max_workers=2) as pool:
        section["rejected"]=list(pool.map(seed,enumerate(lines)))
    section["commands"][start:]=sorted(section["commands"][start:])
    section=report["rung1"]={}
    proof=json.loads(run(laser,"verify",src,"--target=native64","--lean","--json"))
    assert proof["ok"] and proof["lean_certify_ok"]
    n=proof["lean_approved_sites"]
    section.update(approved=n,residual=proof["lean_total_sites"]-n)
    build()
    section=report["wasm32"]={}
    wasm=work/"port.wasm"
    run(laser,"build",test,"--target=wasm32","--wasm-ld-arg","-zstack-size=1048576","--lean","--release","-o",wasm)
    count=int(run("node","oracle/wasm.js",wasm).split()[-1])
    assert count==verdict["passed"]
    section.update(passed=count)

report["source_sha256"]=sha(raw)
def harvest():
    case=(reference/"tests/protocol.rs").read_text()
    declarations="\n".join(re.findall(r'(?m)^const .*?;$',case))
    for name,scope,kind in [("EXTERNAL","authorization_refuses_external","&str"),("CUSTOM","authorization_accepts_only","(&str,u16)"),("LOOPBACK","authorization_accepts_explicit","&str")]:
        group=case.split("fn "+scope)[1].split(" in [",1)[1].split("] {",1)[0]
        declarations+=f"\nconst {name}:&[{kind}]=&[{group}];"
    (work/"inputs.rs").write_text(declarations)
harvest()
def rust_tests(pkg):
    try:
        result=run("cargo","test",*cargo,"-p",pkg,"--no-fail-fast","--","--test-threads=1")
    except RuntimeError:
        # Keep every target's counts and failing test names in the evidence.
        log=(work/"last.log").read_text()
        section[pkg]=dict(passed_lines=len(re.findall(r"(?m)^test \S+ \.\.\. ok$",log)),
                          results=re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored",log),
                          failed=re.findall(r"(?m)^test (\S+) \.\.\. FAILED$",log),
                          unfinished=re.findall(r"(?m)^test (\S+) \.\.\. (?:error|$)",log))
        raise
    counts=re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored",result)
    assert counts
    section[pkg]=dict(passed=sum(int(a) for a,b in counts),ignored=sum(int(b) for a,b in counts))


def bench():
    global section
    section={}
    build()
    ex="bench_"+name
    install(Path("oracle/bench.rs"),crate/f"examples/{ex}.rs")
    run("cargo","rustc",*cargo,"--release","--example",ex,"--","-Lnative="+str(abi),"-lstatic=port")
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
    # Replace only the I/O carrier. The original header parsing, size
    # checks, body reads and field selection run over a fresh input slice.
    wire=(reference/"src/wire.rs").read_text()
    old="fn read_request(stream: &TcpStream)"
    assert wire.count(old)==1
    (work/"cursor.rs").write_text(wire[:wire.index("/// Read one request")].replace(old,"pub fn read_request(stream: &[u8])"))
    cli=(reference/"src/bin/exact-auth-idp.rs").read_text()
    body=cli[cli.index("    let mut port"):cli.index("    let idp =")]
    body=body.replace("env::args().skip(1)","args")
    (work/"flags.rs").write_text("use std::io;\nfn flags(args: impl Iterator<Item=String>) -> io::Result<(u16,Option<String>,u32)> {\n"+body+
        """    let f=config.faults;
    let bits=[f.wrong_state,f.wrong_iss,f.access_denied,f.http_500_token,f.malformed_token_json,f.expired_token]
        .into_iter().enumerate().fold(0u32, |a,(i,b)|a|((b as u32)<<i));
    Ok((port,config.default_account,bits))
}
""")
    install(Path("oracle/compare.rs"),crate/f"examples/{ex}.rs")
    run("cargo","rustc",*cargo,"--release","--example",ex,"--","-Lnative="+str(abi),"-lstatic=port")
    result=run(target/"release/examples"/ex)
    _,total,redirects,heads=result.split()
    assert int(total)>=1_000_000 and 0<int(redirects)<int(total) and 0<int(heads)<int(total)
    section.update(provider=int(total),redirects=int(redirects),headers=int(total),parsed=int(heads),cli=int(total))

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
    shutil.copy2(target/"debug/exact-auth-idp",work/"rust-idp")
    install(Path("oracle/adapter/build.rs"),crate/"build.rs")
    install(Path("oracle/adapter/cli.rs"),crate/"src/bin/exact-auth-idp.rs")
    types=(reference/"src/lib.rs").read_text().split("/// Refresh answers")[0]
    types=types[types.index("use std::io;"):]
    (crate/"src/lib.rs").write_text(types+Path("oracle/adapter/lib.rs").read_text()+
        '\n#[cfg(test)] mod protocol;\n#[cfg(test)] mod wire;\n')
    wire=(reference/"src/wire.rs").read_text()
    (crate/"src/wire.rs").write_text(wire[wire.index("pub struct Request"):wire.index("impl Response")])
    protocol=(reference/"src/protocol.rs").read_text()
    tests=protocol[protocol.index("#[cfg(test)]\n#[test]"):]
    (crate/"src/protocol.rs").write_text(Path("oracle/adapter/private.rs").read_text()+"\n"+tests)
    section["private_tests_sha256"]=sha(tests)
    (crate/"examples/vectors_auth.rs").unlink(missing_ok=True)
    (crate/"examples/compare_auth.rs").unlink(missing_ok=True)
    run("cargo","build",*cargo,"--bin","exact-auth-idp")
    client=["python3","oracle/adapter/client.py",target/"debug/exact-auth-idp",work/"rust-idp"]
    checks=run(*client)
    section["cli_cases"]=checks.splitlines().count("cli passed")
    section["socket_cases"]=int(re.search(r"sockets (\d+)", checks)[1])
    assert section["cli_cases"] and section["socket_cases"]
    rust_tests(package)

    # Build a scratch copy with independently selectable missing calls.
    # This runs before the dependent suite so that a dependent failure
    # cannot hide it.
    # Compare each faulty input through the same clients as the positive run.
    lib=crate/"src/lib.rs"
    binary=crate/"src/bin/exact-auth-idp.rs"
    intact=[p.read_text() for p in (lib,binary)]
    try:
        mutant=intact[0]
        for entry,begin,stop,early in [
            ("read","let want = ffi::id_read",";", "-1"),
            ("respond","let n = ffi::id_respond",";", "0"),
            ("write","let mut n =\n                        ffi::id_write",";", "0"),
        ]:
            pos=mutant.index("=",mutant.index(begin))+1
            end=mutant.index(stop,pos)
            mutant=mutant[:pos]+f' if std::env::var("SKIP_IDP").as_deref()==Ok("{entry}") {{ {early} }} else {{ '+mutant[pos:end]+' }'+mutant[end:]
        lib.write_text(mutant)
        binary.write_text(intact[1].replace("let code = ffi::id_arg(&mut state, text, arg.is_none()).unwrap();",
            'let code = if std::env::var("SKIP_IDP").as_deref()==Ok("arg") { 5 } else { ffi::id_arg(&mut state, text, arg.is_none()).unwrap() };'))
        run("cargo","build",*cargo,"--bin","exact-auth-idp")
        refused=[]
        for entry in ("arg","read","respond","write"):
            os.environ["SKIP_IDP"]=entry
            result=run(*client,reject=True)
            assert ("AssertionError" in result or "RemoteDisconnected" in result),result
            refused.append(entry)
        section["bypass_rejected"]=refused
    finally:
        os.environ.pop("SKIP_IDP",None)
        for path,old in zip((lib,binary),intact): path.write_text(old)
    rust_tests("exact-auth-oauth")

main()
