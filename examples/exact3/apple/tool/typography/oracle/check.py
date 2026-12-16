"""Regenerate vectors from the pinned test inputs. All products stay in scratch."""
import resource, hashlib, json, os, platform, re, subprocess, sys
from pathlib import Path

root = Path.cwd()
work = Path(os.environ["TMPDIR"]).resolve()
rust = Path(os.environ["RUST_TREE"]).resolve()
tests = rust / "apple/tool/tests"
laser = os.environ["LASER"]
native = os.environ.copy()
if os.getenv("AT_SDKROOT"):
    native["SDKROOT"] = os.environ["AT_SDKROOT"]
elif sys.platform == "darwin":
    toolchain = subprocess.check_output(["xcode-select", "-p"], text=True).strip()
    sdks = Path(Path(toolchain).anchor) / "Library/Developer/CommandLineTools/SDKs"
    for sdk in sorted(sdks.glob("MacOSX26*.sdk")):
        native["SDKROOT"] = str(sdk)
        break

def run(cmd, cwd=work, env=None, both=False):
    p = subprocess.run(cmd, text=True, cwd=cwd, env=env, capture_output=True)
    if p.returncode:
        print(p.stderr[-4000:], p.stdout[:1500], flush=True)
        raise RuntimeError(f"{cmd[:6]} exited {p.returncode}")
    return p.stdout + (p.stderr if both else "")

def build(args):
    log = run([laser,"build",*args],env=native,both=True)
    counts = re.search(r"(\d+)/(\d+) CheckIr sites approved|LEAN (\d+)/(\d+)",log)
    approved,total = [int(x) for x in counts.groups() if x is not None]
    print(args[0],approved,"approved,",total-approved,"residual",flush=True)
    return dict(command="laser build "+" ".join(args),approved=approved,residual=total-approved)

def sources():
    return "\n".join(Path(line).read_text() for line in Path("order").read_text().splitlines())

cargo = ["cargo","test","--offline","--locked","-p","exact-apple-tool","--test","text_styles"]
def libraries():
    messages=run(cargo+["--no-run","--message-format=json"],rust)
    files={}
    paths=set()
    for line in messages.splitlines():
        item=json.loads(line)
        if item["reason"]!="compiler-artifact": continue
        for name in item["filenames"]:
            if name.endswith((".rlib",".dylib",".so")):
                paths.add(str(Path(name).parent))
                files[item["target"]["name"]]=name
    args=["rustc","--edition=2024","-Awarnings","-Cdebuginfo=0"]
    for p in sorted(paths): args+=["-L","dependency="+p]
    for lib in ["serde_json","exact_apple_tool","contract","exact_plan"]:
        args+=["--extern",lib+"="+files[lib]]
    return args

def extract():
    parent=(tests/"text_styles.rs").read_text()
    line=(tests/"typography/line_height.rs").read_text()
    text=re.search(r"const WIDTH_TOLERANCE: .*",parent)[0]+"\n"
    text+=line[line.index("fn geometry"):line.index("#[test]")]
    body=line[line.index("    let good ="):line.index("fn line_fixture")]
    body=body.replace("assert!(geometry(&good)", "record(&good); boundaries(&good); assert!(geometry(&good)")
    body=body.replace("assert!(geometry(&seed)", "record(&seed); assert!(geometry(&seed)")
    text+="fn harvested_geometry(){\n"+body
    (work/"reference.inc").write_text(text)

def harvest():
    extract()
    args=libraries()
    (work/"reference.rs").write_bytes(Path("oracle/reference.rs").read_bytes())
    run(args+["reference.rs","-o","reference"])
    return run(["./reference"])

def lit(h):
    return 'b"'+''.join(f'\\x{x:02x}' for x in bytes.fromhex(h))+'"'

def replay(rows):
    result=[]
    for i,(kind,*data,expected) in enumerate(rows):
        names=["pairs","baselines","expected_baselines","pixels","expected_pixels"]
        assert kind=="geometry" and len(data)==len(names)
        params=", ".join(n+": "+lit(x) for n,x in zip(names,data))
        body=f"return at_typography_geometry({params})=={expected}"
        result.append(f"pub fn test_at_typography_{kind}_{i}() -> bool:\n\tfacets fuel\n\t{body}\n")
    return "\n".join(result)

def verify(source,rows):
    program=source+"\n"+replay(rows)
    (work/"tests.lsrk").write_text(program)
    cmd=["test","tests.lsrk","--json","--pilot-fuel","200000000"]
    report=json.loads(run([laser,*cmd],env=native))
    assert report["ok"] and report["passed"]==program.count("pub fn test_") and report["failed"]==0
    assert [(e["path"],e["status"]) for e in report["entries"]]==[("tests.lsrk","complete")]
    assert report["arms"]==["native-o3","native-asan-ubsan","pilot"]
    print(report["passed"],"passed on",report["arms"],flush=True)
    return dict(command="laser "+" ".join(cmd),passed=report["passed"],arms=report["arms"])

def benchmark(rows):
    (work/"pairs.bin").write_bytes(b"".join(bytes.fromhex(r[1]) for r in rows if r[0]=="geometry"))
    (work/"bench.rs").write_bytes(Path("oracle/bench.rs").read_bytes())
    run(["rustc","--edition=2024","-O","bench.rs","-L",".","-lstatic=typography","-o","bench"])
    proc=subprocess.Popen(["./bench"],cwd=work,stdout=subprocess.PIPE,text=True)
    text=proc.stdout.read()
    _,status,usage=os.wait4(proc.pid,0)
    proc.returncode=os.waitstatus_to_exitcode(status)
    assert proc.returncode==0
    result=dict(workload="projected geometry",columns=["calls","rust_ns","k_ns","checksum"],
                samples=[list(map(int,line.split())) for line in text.splitlines()],
                combined_peak_bytes=usage.ru_maxrss*(1 if sys.platform=="darwin" else 1024),
                host=platform.platform(),compiler=os.environ["K_PIN"],rustc=run(["rustc","--version"]).strip())
    print(json.dumps(result,indent=2))
    Path("oracle/baseline.json").write_text(json.dumps(result,indent=2)+"\n")

def wasm(result):
    portable=(work/"tests.lsrk").read_text().replace("pub fn test_", "@export_abi\npub fn test_")
    (work/"portable.lsrk").write_text(portable)
    info=build(["portable.lsrk","--release","--lean","--target=wasm32","-o","tests.wasm"])
    info["passed"]=int(run(["node",str(root/"oracle/wasm.js"),str(result["passed"])]))
    result["wasm"]=info

def main():
    mode=sys.argv[1:]
    source=sources()
    (work/"typography.lsrk").write_text(source)
    lean=build(["typography.lsrk","--release","--lean","--static-lib","libtypography.a","--emit-abi","abi"])
    if mode==["build"]: return
    file=Path("oracle/vectors.jsonl")
    if mode not in (["replay"],["bench"]):
        raw=harvest()
        if mode==["harvest"]: file.write_text(raw)
        if file.read_text()!=raw: raise ValueError("Rust results changed")
    rows=[json.loads(line) for line in file.read_text().splitlines()]
    if mode==["bench"]: return benchmark(rows)
    result=verify(source,rows)
    wasm(result)
    if mode==["replay"]: return
    from controls import check
    result["refused"]=check(work,laser,native,result["passed"])
    from adapter.check import integration
    adapter=integration(work,tests,libraries(),run)
    version=run([laser,"--version"]).strip()
    assert os.environ["K_PIN"] in version
    evidence=dict(compiler=os.environ["K_PIN"],laser=version,exact3=os.environ["EXACT3_PIN"],
        host=platform.platform(),rustc=run(["rustc","--version"]).strip(),rung1=lean,
        geometry_adapter=adapter,source_sha256=hashlib.sha256(source.encode()).hexdigest(),
        differential=dict(oracle=" ".join(cargo)+" --no-run --message-format=json; rustc reference.rs; ./reference",
            vectors=len(rows),**result))
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")

if __name__=="__main__": main()
