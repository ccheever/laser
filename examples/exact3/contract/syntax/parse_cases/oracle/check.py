from pathlib import Path
import hashlib, json, os, platform, re, shutil, subprocess, sys
import integration, replay
from adapter.audit import passed

oracle = Path(__file__).resolve().parent
group = oracle.parent
syntax = group.parent
work = Path.cwd()
laser = os.environ["LASER"]
env = os.environ
steps = []


def run(*args, cwd=work, output=None, **kwargs):
    cmd = list(map(str, args))
    label = " ".join(cmd)
    for path, key in [(laser, "$LASER"), (str(work), "$WORK"), (str(syntax), "$SYNTAX"),
                      (env["CARGO_TARGET_DIR"], "$CARGO_TARGET_DIR"), (env.get("RUST_TREE", "-unset-"), "$RUST_TREE")]:
        label = label.replace(path, key)
    label = label.replace(sys.executable, "python3").replace(str(syntax.parents[1]), "$SYNTAX/../..")
    print(label, flush=True)
    steps.append(label)
    result = subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,**kwargs)
    raw = result.stdout
    if output:
        Path(output).write_bytes(raw)
    if result.returncode:
        print(raw.decode(errors="replace")[-2500:])
        result.check_returncode()
    return raw.decode()


def compile_reference():
    tree = Path(env["RUST_TREE"]).resolve()
    artifacts = run("cargo", "build", "--offline", "--locked", "-p", "contract-syntax",
                    "--release", "--message-format=json", cwd=tree)
    libs = {}
    for row in map(json.loads, artifacts.splitlines()):
        if row["reason"] == "compiler-artifact":
            for path in row["filenames"]:
                if path.endswith(".rlib"):
                    libs[row["target"]["name"]] = Path(path)
    deps = sorted({p.parent for p in libs.values()})
    return ["-Ldependency="+str(d) for d in deps]+["--extern", "contract_syntax="+str(libs["contract_syntax"])]


def build():
    print(run(sys.executable, syntax.parents[1]/"base/refresh.py",syntax/"vendor/base"))
    print(run(sys.executable, syntax/"oracle/join.py",work))
    with open("joined.lsrk","a") as out:
        out.write((syntax/"oracle/adapter/view.lsrk").read_text())
    native = run(laser,"build","joined.lsrk","--release","--lean","--target=native64",
                 "--emit-abi",work/"abi","--static-lib",work/"libjoined.a",output="native.log")
    wasm = run(laser,"build","graph.lsrk","--release","--lean","--target=wasm32",
               "--wasm-export","laser_cs_known_unit_static","--wasm-export","laser_cs_scan_raw",
               "--wasm-export","laser_cs_lex","-o","graph.wasm",output="wasm.log")
    a,b = map(int,re.search(r"(\d+)/(\d+) CheckIr sites approved by Lean",native).groups())
    c,d = map(int,re.search(r"LEAN (\d+)/(\d+)",wasm).groups())
    return dict(native=dict(approved=a,residual=b-a),wasm=dict(approved=c,residual=d-c))


def measure(cmd, path):
    with open(path,"wb") as f:
        proc = subprocess.Popen(cmd,stdout=f)
        _,status,usage = os.wait4(proc.pid,0)
        proc.returncode = os.waitstatus_to_exitcode(status)
        assert proc.returncode==0,cmd
    peak = usage.ru_maxrss*(1 if sys.platform=="darwin" else 1024)
    print(Path(path).read_text(), "Peak RSS bytes",peak,flush=True)
    return peak


def bench(libs):
    run(sys.executable,syntax/"oracle/join.py",work,"lex","tree")
    run(laser,"build","joined.lsrk","--release","--lean","--target=native64",
        "--emit-abi",work/"abi","--static-lib",work/"libjoined.a")
    run("rustc","--edition","2024","-C","panic=abort","--crate-name","syntax_ffi",
        "--crate-type","rlib","abi/joined.rs","-O","-L",work,"-l","static=joined","-o","libsyntax_ffi.rlib")
    run("rustc","--edition","2024","-C","panic=abort","-O",oracle/"bench.rs",*libs,
        "--extern","syntax_ffi=libsyntax_ffi.rlib","-o","bench")
    measure(["./bench"],"bench.csv")
    for mode in ("rust","k"):
        measure(["./bench",mode],mode+".log")


def parity(file):
    code = Path(file).read_text()
    wanted = re.findall(r"pub fn (test_cs_cases_\w+)",code)
    result = json.loads(run(laser,"test",file,"--pilot-fuel","1000000000","--json",output=file+".json"))
    assert result["ok"] and result["passed"]==len(wanted)>0 and result["failed"]==0
    entry, = result["entries"]
    assert entry["path"]==file and entry["status"]=="complete"
    assert sorted(row["name"] for row in entry["tests"] if row["status"]=="passed")==sorted(wanted)
    print(file,result["passed"],"three-arm tests passed",flush=True)
    return result["passed"]


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def collect(libs):
    run(sys.executable,oracle/"harvest.py","setup")
    with open("capture.log","w") as log:
        out = run("cargo","test","--offline","--locked","-p","contract-syntax","--lib","--tests",
                  "--no-fail-fast","--","--nocapture",cwd=work/"work",stderr=log,
                  env=dict(env,CS_CASES=str(work/"capture.bin"),RUST_TEST_THREADS="1",
                           CARGO_ENCODED_RUSTFLAGS="-Ldependency="+str(work)))
    Path("harvest.log").write_text(out)
    print(run(sys.executable,oracle/"harvest.py","split"))
    flags = ["rustc","--edition","2024","-O","-C","panic=abort"]
    run(*flags,oracle/"observe.rs",*libs,"--cfg","reference","-o","reference",
        env=dict(env,LEX_OBSERVER=str(syntax/"oracle/vectors.rs")))
    print(run("./reference","stock.bin",output="reference.log"))
    vectors = ""
    for stem in ("census","focused"):
        run(*flags,oracle/(stem+".rs"),*libs,"-o",stem)
        vectors += run("./"+stem,output=stem+".vectors")
        if stem=="census":
            assert Path("census.vectors").read_bytes()==(oracle/"census.vectors").read_bytes()
    Path("focus").mkdir()
    run(sys.executable,syntax/"oracle/join.py",work/"focus","lex","tree","members","cursor","expr","decl")
    cases = Path("focus/joined.lsrk").read_text()
    for name in ("census","focused"):
        cases += (oracle/(name+".lsrk")).read_text()
    Path("cases.lsrk").write_text(cases+vectors)
    rows = json.loads(Path("producers.json").read_text())
    return dict(syntax=passed(out), producers=len(rows), calls=sum(sum(r["calls"].values()) for r in rows.values()),
                corpus=re.findall(r"(\d+) converted \+ idempotent, (\d+) intentionally syntax-invalid, 0 failures",out),
                files={p:sum(t["file"]==p for t in rows.values()) for p in sorted({t["file"] for t in rows.values()})})


def compare(libs):
    shutil.copyfile("abi/joined.rs","syntax.rs")
    run("rustc","--edition","2024","-O","-C","panic=abort",syntax/"oracle/compare.rs",*libs,
        "-L",work,"-l","static=joined","-o","compare",env=dict(env,K_ABI=str(work)))
    native = run("./compare")
    wasm = run("node",syntax/"oracle/wasm.js","graph.wasm")
    print(native,wasm,flush=True)
    count = replay.generate()
    assert int(re.search(r"(\d+) native vectors matched",native)[1])==count
    assert int(re.search(r"(\d+) Wasm scans matched",wasm)[1])==count
    proof = {}
    for file in ("cases.lsrk","streams.lsrk"):
        log = run(laser,"verify",file,"--lean","--target=native64",output=file+".proof")
        a,b = map(int,re.search(r"(\d+)/(\d+) sites Lean-certified",log).groups())
        proof[file] = dict(approved=a,residual=b-a,passed=parity(file))
    return dict(lexer_vectors=count, native=native.splitlines(), wasm=wasm.splitlines(),
                replays=proof, mutations=mutations())


def mutations():
    import faults
    return faults.check(steps)


def main():
    if sys.argv[1:]==["build"]:
        print(build())
        return
    libs = compile_reference()
    if sys.argv[1:]==["bench"]:
        bench(libs)
        return
    assert not sys.argv[1:]
    harvest = collect(libs)
    proofs = build()
    differential = compare(libs)
    report = integration.run_suite(run)
    assert report["syntax"]==harvest["syntax"]
    result = run("./adapted","adapted.bin")
    assert result==Path("reference.log").read_text().split("\n",1)[1]
    if Path("adapted.bin").read_bytes()!=Path("stock.bin").read_bytes():
        import faults
        faults.first_difference()
    print(result)
    differential["reference"] = Path("reference.log").read_text().splitlines()
    differential["equal_answers"] = digest("stock.bin")
    vectors = {f:digest(f) for f in ("producers.json","inputs.bin","queries.bin","cases.bin","focused.vectors","census.vectors","stock.bin")}
    saved = oracle/"vectors.json"
    if saved.exists():
        assert json.loads(saved.read_text())==vectors,"stock corpus changed"
    Path("vectors.json").write_text(json.dumps(vectors,indent=2)+"\n")
    evidence = dict(compiler_pin=env["K_PIN"],exact3_pin=env["EXACT3_PIN"],
                    rustc=run("rustc","--version").strip(),host=platform.platform(),
                    harvest=harvest,rung1=proofs,rung2=differential,rung3=report,
                    sources=json.loads(Path("joined.json").read_text()),commands=steps)
    result = json.dumps(evidence,indent=2)+"\n"
    Path("evidence.json").write_text(result)
    (group/"evidence.json").write_text(result)
    print("All parser case checks passed")


if __name__=="__main__":
    main()
