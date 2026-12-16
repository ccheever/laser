"""Regenerate vectors from the pinned test inputs. All products stay in scratch."""
import functools, hashlib, json, os, platform, re, subprocess, sys
from pathlib import Path

root = Path.cwd()
work = Path(os.environ["TMPDIR"]).resolve()
rust = Path(os.environ.get("RUST_TREE",work/"absent-reference")).resolve()
out = Path(os.environ["TYPO_OUT"])
tests = rust / "apple/tool/tests"
laser = os.environ["LASER"]
native = os.environ.copy()
if os.getenv("AT_SDKROOT"):
    native["SDKROOT"] = os.environ["AT_SDKROOT"]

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
    from providers import providers
    return providers()+"\n".join(Path(line).read_text() for line in Path("order").read_text().splitlines())

cargo = ["cargo","test","--offline","--locked","-p","exact-apple-tool","--test","text_styles"]
@functools.lru_cache(maxsize=1)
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
    for lib in ["serde_json","exact_apple_tool","contract","exact_plan","tempfile"]:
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
    from fixtures import fixtures
    text+=fixtures(tests)+Path("oracle/fixtures.rs").read_text()
    (work/"reference.inc").write_text(text)

def harvest():
    extract()
    args=libraries()
    (work/"reference.rs").write_bytes(Path("oracle/reference.rs").read_bytes())
    run(args+["reference.rs","-o","reference"])
    return "\n".join(dict.fromkeys(run(["./reference"]).splitlines()))+"\n"

from replay import replay
import sizes

def verify(source,rows):
    import runner
    traces=list(map(json.loads,Path("oracle/runner.jsonl").read_text().splitlines()))
    program=source+"\n"+replay(rows)+"\n"+runner.cases(traces)
    program+="\n"+sizes.cases(list(map(json.loads,Path("oracle/sizes.jsonl").read_text().splitlines())))
    program+="\n"+"\n".join(p.read_text() for p in sorted(Path("oracle").glob("*_limits.lsrk")))
    (work/"tests.lsrk").write_text(program)
    cmd=["test","tests.lsrk","--json","--pilot-fuel","200000000"]
    report=json.loads(run([laser,*cmd],env=native))
    assert report["ok"] and report["passed"]==program.count("pub fn test_") and report["failed"]==0
    assert [(e["path"],e["status"]) for e in report["entries"]]==[("tests.lsrk","complete")]
    assert report["arms"]==["native-o3","native-asan-ubsan","pilot"]
    print(report["passed"],"passed on",report["arms"],flush=True)
    actual=report["entries"][0]["tests"]
    assert [t["name"] for t in actual]==re.findall(r"^pub fn (test_\w+)\(",program,re.M)
    assert all(t["status"]=="passed" for t in actual)
    return dict(command="laser "+" ".join(cmd),passed=len(actual),arms=report["arms"])

def benchmark(rows):
    from replay import lit
    data=[r for r in rows if r[0]=="geometry"]
    cases=["["+','.join(lit(x) for x in r[1:6])+"]" for r in data]
    (work/"bench_rows.inc").write_text("&["+",\n".join(cases)+"]")
    (work/"bench.rs").write_bytes(Path("oracle/bench.rs").read_bytes())
    run(["rustc","--edition=2024","-O","bench.rs","-L",".","-lstatic=typography","-o","bench"])
    samples=[]
    for i in range(9):
        sample={}
        for arm in (["rust","k"] if i%2==0 else ["k","rust"]):
            proc=subprocess.Popen(["./bench",arm],cwd=work,stdout=subprocess.PIPE,text=True)
            text=proc.stdout.read()
            _,status,usage=os.wait4(proc.pid,0)
            proc.returncode=os.waitstatus_to_exitcode(status)
            assert proc.returncode==0
            calls,ns,checksum=map(int,text.split())
            assert calls==len(data)*4096 and checksum==sum(r[-1] for r in data)*4096
            sample[arm]=dict(ns=ns,peak_bytes=usage.ru_maxrss*(1 if sys.platform=="darwin" else 1024))
        print(sample,flush=True)
        samples.append(sample)
    result=dict(workload="projected geometry with exact value loans",calls=calls,checksum=checksum,
                samples=samples,host=platform.platform(),compiler=os.environ["K_PIN"],
                rustc=run(["rustc","--version"]).strip(),load=run(["uptime"]).strip())
    (out/"baseline.json").write_text(json.dumps(result,indent=2)+"\n")

def wasm(result):
    portable=(work/"tests.lsrk").read_text().replace("pub fn test_", "@export_abi\npub fn test_")
    (work/"portable.lsrk").write_text(portable)
    info=build(["portable.lsrk","--release","--lean","--target=wasm32","-o","tests.wasm"])
    info["passed"]=int(run(["node",str(root/"oracle/wasm.js"),str(result["passed"])]))
    result["wasm"]=info

def main():
    mode=sys.argv[1:]
    if mode not in ([],["full"],["differential"],["harvest"],["replay"],["build"],["bench"]):
        raise SystemExit("unknown typography check mode")
    version=run([laser,"--version"]).strip()
    pin=re.search(r"\bgit=([a-f0-9]{40})\b",version)[1]
    assert pin==os.environ["K_PIN"]
    source=sources()
    (work/"typography.lsrk").write_text(source)
    lean=build(["typography.lsrk","--release","--lean","--static-lib","libtypography.a","--emit-abi","abi"])
    if mode==["build"]: return
    file=Path("oracle/vectors.jsonl")
    if mode not in (["replay"],["bench"]):
        raw=harvest()
        if mode==["harvest"]:
            (out/"vectors.jsonl").write_text(raw)
            return
        if file.read_text()!=raw: raise ValueError("Rust results changed")
    rows=[json.loads(line) for line in file.read_text().splitlines()]
    if mode==["bench"]: return benchmark(rows)
    probe_rows=list(map(json.loads,Path("oracle/probes.jsonl").read_text().splitlines()))
    if mode!=["replay"]:
        from probes import capture
        actual=list(capture(tests,work,libraries(),run))
        assert actual==probe_rows,"Swift inputs changed"
    import runner
    traces=Path("oracle/runner.jsonl").read_text()
    if mode!=["replay"]:
        assert runner.capture(work,tests,libraries(),run)==traces
    size_rows=Path("oracle/sizes.jsonl").read_text()
    if mode!=["replay"]:
        assert sizes.capture(work,tests,libraries(),run)==size_rows
    rows+=probe_rows
    result=verify(source,rows)
    wasm(result)
    if mode==["replay"]: return
    from collections import Counter
    result["inputs"]=dict(Counter(r[0] for r in rows),runner=len(traces.splitlines()),sizes=len(size_rows.splitlines()))
    result["observations"]=sum(len(r[-1])//10 for r in rows if r[0]=="schedule")
    from controls import check
    result["refused"]=check(work,laser,native)
    from adapter.check import integration
    adapter=integration(work,tests,libraries(),run)
    import generated
    result["generated"]=generated.compare(work,tests,libraries(),run)
    rustc=run(["rustc","--version"]).strip()
    assert rustc.split()[1]==os.environ["RUSTUP_TOOLCHAIN"]
    evidence=dict(compiler=pin,laser=version,exact3=os.environ["EXACT3_PIN"],
        host=platform.platform(),rustc=rustc,rung1=lean,
        geometry_adapter=adapter,source_sha256=hashlib.sha256(source.encode()).hexdigest(),
        differential=dict(oracle=" ".join(cargo)+" --no-run --message-format=json; rustc reference.rs; ./reference",
            vectors=sum(result["inputs"].values()),**result))
    if not mode or mode==["full"]:
        from sweeps import survey
        evidence["differential"]["survey"]=survey(work)
    import report
    evidence["inventory"]=report.inventory(rust)
    evidence["stock"]=report.stock(rust,run,cargo)
    evidence["rung3"],failures=report.host(mode,work)
    evidence["benchmark"]=dict(command="./check.sh bench",raw="oracle/baseline.json")
    (out/"evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")

    print("Evidence written to",out/"evidence.json",flush=True)
    if failures: raise SystemExit("host checks failed: "+str(failures))
if __name__=="__main__": main()
