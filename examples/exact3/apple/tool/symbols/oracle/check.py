from pathlib import Path
import hashlib, json, os, platform, random, re, shutil, subprocess, sys

work = Path(os.environ["TMPDIR"]).resolve()
tree = Path(os.environ["RUST_TREE"]).resolve()
laser = os.environ["LASER"]
def native_environment():
    # The bundled linker cannot read the arm64e.x1 stubs in macOS 27.
    env = os.environ.copy()
    if sys.platform != "darwin":
        return env
    sdk = env.get("AT_SDKROOT")
    if not sdk and shutil.which("pkgutil"):
        package = "com.apple.pkg.CLTools_SDK_macOS_LMOS"
        def receipt(option):
            return subprocess.run(["pkgutil", option, package], text=True,
                                  capture_output=True).stdout.splitlines()
        root = next((line.partition(": ")[2] for line in receipt("--pkg-info")
                     if line.startswith("location: ")), "")
        if root:
            sdk = next((str(Path(root) / f) for f in receipt("--files")
                        if re.search(r"SDKs/MacOSX26[.0-9]*\.sdk$", f)
                        and (Path(root) / f).is_dir()), None)
    if sdk:
        env["SDKROOT"] = sdk
    return env

def run(args, cwd=work, data=None, env=None):
    r = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE,
                       stderr=subprocess.STDOUT, input=data, env=env)
    if r.returncode:
        raise RuntimeError(r.stdout[-3500:])
    return r.stdout

def build():
    base = Path("../../../base/refresh.py")
    if base.exists():
        print(run([sys.executable, str(base), "vendor/base"], Path.cwd()))
    # The lead also runs group checks in a copy lacking the snapshot tree.
    for name,digest in {"text":"dc0a4d870ca6474b0e65019bef5210c809c309cb76709fe9351e403344cee866",
                        "radix":"51ee41282c02c0a3dd071fbb325107000222a7f1e57ded1d041cedb8ce88e76a"}.items():
        f=Path("vendor/base")/(name+".lsrk")
        if hashlib.sha256(f.read_bytes()).hexdigest()!=digest: raise ValueError("modified base 006 "+name)
        print(f,"matches snapshot 006")
        shutil.copyfile(f,work/f.name)
    shutil.copyfile(os.getenv("SYMBOL_TYPES","../types.lsrk"),work/"types.lsrk")
    source = "\n".join(Path(p).read_text() for p in Path("order").read_text().splitlines())
    (work/"symbols.lsrk").write_text(source)
    args = ["build","symbols.lsrk","--release","--lean","--static-lib","libsymbols.a","--emit-abi","abi"]
    if sys.argv[1:]==["mutant"]: return source,None
    log = run([laser,*args])
    print(log[:500], flush=True)
    a,b = map(int,re.search(r"LEAN (\d+)/(\d+)",log).groups())
    return source,dict(command="laser "+" ".join(args),approved=a,residual=b-a)

# Match the optimized reference's u64 arithmetic for the ledger oracle.
# Do not change the workspace profiles or the integration test environment.
cargo_command = ["cargo","build","--offline","--locked","--lib","-p","exact-apple-tool",
                 "--config","profile.dev.package.exact-apple-tool.opt-level=3",
                 "--config","profile.dev.package.exact-apple-tool.overflow-checks=false",
                 "--message-format=json"]

def rust():
    cmd = cargo_command
    with (work/"cargo.jsonl").open("w") as out:
        subprocess.run(cmd,cwd=tree,stdout=out,check=True,env=dict(os.environ,CARGO_TARGET_DIR=str(work/"reference-target")))
    libs = [f for x in (work/"cargo.jsonl").read_text().splitlines() for f in json.loads(x).get("filenames",[]) if f.endswith((".rlib",".dylib",".so"))]
    lib, = [f for f in libs if Path(f).name.startswith("libexact_apple_tool")]
    return ["--extern","exact_apple_tool="+lib,*["-Ldependency="+d for d in sorted({str(Path(f).parent) for f in libs})]]

def names(flags):
    run(["rustc","--edition=2021","-O",str(Path("oracle/reference.rs").resolve()),*flags,"-o","reference"])
    test = (tree/"apple/tool/src/ledger_tests.rs").read_text().split("#[test]")[1]
    inputs = re.findall(r'rust_crate\("([^"]*)"\)',test)
    inputs += ["","__R","__RC","__RCs","__RCs_1_","__RC2a9","__ZN0","__ZN1a","__ZN1Z","__ZN2ab","__ZN2a","__ZN1!","__ZN2aa!","__RC2a@C1b","__RCsC1a","__ZN4294967296x","__ZN2é","__ZN1a.","__ZN2a0","__ZN1z","__ZN1A","__ZN19","__ZN2a_"]
    rng = random.Random(1172)
    for _ in range(25):
        x = "".join(rng.choices("azAZ09_/:",k=rng.randrange(1,12)))
        inputs.append(rng.choice(["__ZN","__RC","__RCs5_"])+str(len(x))+x)
    inputs.append("__XC3std")  # A valid root following a non-Rust prefix.
    return run(["./reference"],data="\n".join(inputs)+"\n")

def literal(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'

def vectors(flags):
    src=tree/"apple/tool/src"
    for name in ["vectors.rs","common.rs","files.rs"]:
        shutil.copyfile(Path("oracle")/name,work/name)
    shutil.copyfile(src/"ledger/v0.rs",work/"v0.rs")
    shutil.copyfile(src/"ledger_tests.rs",work/"ledger_tests.rs")
    run(["rustc","--test","--edition=2021","vectors.rs",*flags,"-o","vectors"])
    (work/"actual.tsv").write_text("")
    log=run(["./vectors","--test-threads=1"])
    print(log[-150:])
    count=int(re.search(r"(\d+) passed",log).group(1))
    original=len(re.findall(r"^test tests::.* \.\.\. ok$",log,re.M))
    assert original==(src/"ledger_tests.rs").read_text().count("#[test]")
    return (work/"actual.tsv").read_text(),count,original

def main():
    mode=sys.argv[1:]
    if mode not in ([],["harvest"],["build"],["bench"],["mutant"],["replay"],["mutate"],["integrate"],["all"]):
        raise SystemExit("./check.sh [build|bench|replay|mutate|integrate|all]")
    source, lean = build()
    identity=dict(compiler_pin=os.environ["K_PIN"],exact3_pin=os.environ["EXACT3_PIN"],
                  k_sha256=hashlib.sha256(source.encode()).hexdigest())
    if mode==["mutate"]:
        from automatic import automatic
        automatic(identity)
        return
    if mode==["integrate"]:
        from integrate import run_integration
        result=run_integration(work,tree,identity)
        raise SystemExit(int(any(t["exit"] for t in result["overlay"].values())))
    if sys.argv[1:]==["build"]: return
    if sys.argv[1:]==["bench"]:
        from bench import bench
        return bench(run,work,tree,rust())
    file = Path("oracle/names.tsv")
    if sys.argv[1:] not in (["replay"],["mutant"]):
        flags=rust()
        actual = names(flags)
        rows,oracle_count,original=vectors(flags)
        from debug import table
        run(["rustc","--edition=2021","-O",str(Path("oracle/debug.rs").resolve()),"-o","escape"])
        assert table(run(["./escape"]))==Path("escape.lsrk").read_text()
        path=Path("oracle/vectors.tsv")
        if sys.argv[1:]==["harvest"]: path.write_text(rows)
        assert path.read_text()==rows
        if sys.argv[1:]==["harvest"]: file.write_text(actual)
        assert file.read_text()==actual
    tests = []
    for i,line in enumerate(file.read_text().splitlines()):
        expected,s=line.split("\t")
        tests.append(f"pub fn test_root_{i}() -> bool:\n\treturn at_ledger_rust_crate({literal(s.encode())})=={expected}\n")
    for i,line in enumerate(Path("oracle/vectors.tsv").read_text().splitlines()):
        op,x,y,data,expected=line.split("\t")
        tests.append(f"pub fn test_vector_{i}() -> bool:\n\treturn at_symbols_replay(op: {op},s: {literal(bytes.fromhex(data))},x: {x},y: {y},expected: {literal(bytes.fromhex(expected))})\n")
    tests.extend(t for t in Path("oracle/private.lsrk").read_text().split("@export_abi\n") if t.strip())
    source+="\n"+Path("oracle/replay.lsrk").read_text()
    (work/"replay.lsrk").write_text(source+"\n"+"\n".join("@export_abi\n"+t for t in tests))
    if sys.argv[1:]==["mutant"]:
        run([laser,"build","replay.lsrk","--release","--lean","--target=wasm32","-o","suite.wasm"])
        subprocess.run(["node","--wasm-max-mem-pages=256",str(Path("oracle/wasm.js").resolve()),str(len(tests))],cwd=work,timeout=4,check=True)
        return
    native = native_environment()
    sdk_name = Path(native.get("SDKROOT") or "default").name
    print("Native test SDK", sdk_name, flush=True)
    log = run([laser,"test","replay.lsrk"], env=native)
    print(log[-300:])
    assert f"{len(tests)}/{len(tests)} passed" in log and "3-arm parity" in log
    if sys.argv[1:]==["replay"]: return
    wasm=["build","replay.lsrk","--release","--lean","--target=wasm32","-o","suite.wasm"]
    log=run([laser,*wasm])
    print(log[:350],flush=True)
    a,b=map(int,re.search(r"LEAN (\d+)/(\d+)",log).groups())
    print(run(["node",str(Path("oracle/wasm.js").resolve()),str(len(tests))]))
    if mode==["harvest"]: return
    from generate import generated
    from audit import bypass,seeds
    counts=generated(work,tree,flags,run)
    probe=bypass(work,flags,run)
    directed=seeds(work,laser,len(tests),run)
    record = dict(**identity,host=platform.platform(),rustc=run(["rustc","--version"]).strip(),
                  compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
                  invocation="./check.sh all" if mode==["all"] else "./check.sh",
                  base="006",rung1=lean,
                  rung2=dict(commands=[" ".join(cargo_command),
                      "rustc --test --edition=2021 vectors.rs + pinned Cargo artifacts",
                      "./vectors --test-threads=1","compare oracle/names.tsv and oracle/vectors.tsv",
                      "rustc -O oracle/debug.rs and compare escape.lsrk","laser test replay.lsrk",
                      "laser "+" ".join(wasm),"node oracle/wasm.js "+str(len(tests)),
                      "rustc -O generated.rs + pinned Cargo artifacts + K archive","./generated",
                      "rustc --test probe.rs + K archive","./probe --test-threads=1",
                      "laser build fault.lsrk --release --lean --target=wasm32 -o fault.wasm and node oracle/wasm.js"],
                      oracle_tests=oracle_count,original_tests=original,vectors=len(rows.splitlines())+len(actual.splitlines()),
                      native_sdk=sdk_name,native_per_arm=len(tests),wasm=len(tests),wasm_approved=a,wasm_residual=b-a,
                      generated_per_entry=min(counts.values()),generated_entries=sorted(counts),
                      adapter_probe=probe,directed_rejected=directed))
    if mode==["all"]:
        subprocess.run([sys.executable,"-B","oracle/join.py"],check=True)
        from automatic import automatic
        from integrate import run_integration
        automatic(identity)
        run_integration(work,tree,identity)
    for path,key in [("mutations.json","automatic"),("integration.json","rung3")]:
        if not Path(path).is_file(): continue
        details=json.loads(Path(path).read_text())
        if details["identity"]!=identity: raise RuntimeError("stale evidence "+path)
        if key=="automatic":
            record["rung2"][key]=dict(command=details["command"],ran_in_invocation=mode==["all"],
                seeded=details["seeded"],refused=details["refused"],details=path)
        else:
            record[key]=dict(command="./check.sh integrate",claimed=False,details=path,
                ran_in_invocation=mode==["all"],
                **{name:{k:v for k,v in row.items() if k!="output"} for name,row in details["overlay"].items()})
    if Path("joined.json").exists():
        record["joined_build"]=dict(details="joined.json",ran_in_invocation=mode==["all"])
    Path("evidence.json").write_text(json.dumps(record,indent=2)+"\n")
    if mode==["all"] and any(row["exit"] for row in details["overlay"].values()): raise SystemExit(1)

if __name__=="__main__": main()
