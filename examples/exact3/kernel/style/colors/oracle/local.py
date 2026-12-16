"""Exercise the colors overlay alone, with the lead's workspace, target and report helpers."""
from pathlib import Path
from statistics import median
import hashlib, json, os, re, shutil, subprocess, sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1]/"oracle"))
import check as c, bypass, writers
import receipts, entry, state, counters, toolchain
import run as replay
from overlay import apply
from generated import generated

work = c.work
abi = c.abi
report = c.report
run = c.run
laser = c.laser
target = c.target


def prepare(folder):
    dest = c.workspace(folder)
    package = dest/"kernel/style"
    with (package/"Cargo.toml").open("a") as f:
        f.write('\n[dev-dependencies]\nlibm = "=0.2.16"\nserde = { version = "1.0", features = ["derive"] }\nserde_json = "1.0"\n')
    ex = package/"examples"
    ex.mkdir(exist_ok=True)
    for src, name in [("reference.inc","colors_reference.inc"),("cases.txt","colors_cases.inc"),
                      ("examples.rs","colors.rs"), ("bench.rs","colors_bench.rs")]:
        shutil.copy(here/src, ex/name)
    with (package/"src/style.rs").open("a") as f:
        f.write("\n"+(here/"access.rs").read_text())
    if folder == "integrated":
        apply(dest)
    return ex


def samples(env):
    for folder in ("stock","integrated"):
        c.cargo(folder,"build","-p","exact-kernel-style","--example","colors_bench",
                env=env if folder=="integrated" else None)
    expected = None
    pairs = []
    for i in range(9):
        row = {}
        order = ["stock","integrated","control"]
        order = order[i%3:] + order[:i%3]
        if i%2:
            order.reverse()
        for key in order:
            exe = target/("stock" if key=="control" else key)/"release/examples/colors_bench"
            mac = sys.platform=="darwin"
            opts = ["-l"] if mac else ["-f","%M maximum resident set size"]
            result = subprocess.run([shutil.which("time"),*opts,exe],text=True,capture_output=True,check=True)
            *answers, timing = result.stdout.splitlines()
            ns, checksum = map(int,timing.split())
            if expected is None:
                expected = answers, checksum
            assert expected==(answers,checksum) and len(answers)==10
            rss = int(re.search(r"(\d+)\s+maximum resident set size",result.stderr)[1])
            row[key]=dict(ns=ns,peak_rss_bytes=rss*(1 if mac else 1024))
        pairs.append(row)
        print(row,flush=True)
    report.update(workload="color parse, intern, lookup, clip and CSS",warmup=10000,calls=100000,
                  samples=pairs,outputs=expected)
    for name in ("integrated","control"):
        changes=sorted(100*(p[name]["ns"]/p["stock"]["ns"]-1) for p in pairs)
        report[name]=dict(median_pct=median(changes),range_pct=[changes[0],changes[-1]])


def compare(folder,env):
    result=c.cargo(folder,"run","-p","exact-kernel-style","--example","colors",env=env)
    assert result==(here/"vectors.txt").read_text(), folder+" vector drift"
    c.stage[folder+"_vectors"]=dict(count=len(result.splitlines()),sha256=hashlib.sha256(result.encode()).hexdigest())


def suites(folder,env):
    counts={}
    for package in ["exact-kernel-style","exact-svg-file"]:
        trace=work/(package+".trace")
        trace.unlink(missing_ok=True)
        log=c.cargo(folder,"test","-p",package,env=dict(env,KS_TRACE_PATH=str(trace)) if env else None)
        rows=re.findall(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; .*? (\d+) filtered out",log)
        assert rows and all(a==b==d=="0" for _,a,b,d in rows),log
        counts[package]=sum(int(n) for n,*_ in rows)
        assert counts[package]
        if env:
            calls=sorted(set(trace.read_text().splitlines()))
            assert calls
            c.stage.setdefault("calls",{})[package]=calls
    print(folder,counts,flush=True)
    return counts


def audit(env):
    exe=target/"integrated/release/examples/colors"
    trace=work/"trace"
    trace.unlink(missing_ok=True)
    control=run(exe,env=dict(KS_TRACE_PATH=str(trace)))
    assert control==(here/"vectors.txt").read_text()
    required=set(re.findall(r"(?:k|laser_style)::(ks_\w+)\(", "\n".join(
        f.read_text() for f in here.glob("*.rs") if f.stem not in ("grammar","bench","examples","access"))))
    seen=set(trace.read_text().splitlines())
    assert required<=seen,required-seen
    refused=c.stage["skipped_calls"]=[]
    for name in sorted(seen):
        result=subprocess.run([exe],capture_output=True,text=True,timeout=30,env=dict(os.environ,KS_SKIP_K=name))
        assert result.returncode or result.stdout!=control,name
        refused.append(name)
    c.stage["entry_controls"]=entry.challenge(c,env,required)


def check():
    report["group"]="colors"
    for d in (abi,work/"stock",work/"integrated"):
        if d.exists():
            shutil.rmtree(d)
    abi.mkdir(parents=True)
    identity=toolchain.compiler(run,laser)
    report["compiler_pin"]=identity["pin"]
    report["compiler_version"]=identity["version"]
    if not c.standalone:
        report["rustc"]=run("rustc","--version").strip()
        assert report["rust_pin"] and report["rustc"].split()[1]==os.environ["RUSTUP_TOOLCHAIN"]
        import csv
        ledger=list(csv.DictReader((here.parent/"coverage.csv").open()))
        counts={row["rust_path"]:(c.rust/row["rust_path"]).read_bytes().count(b"\n") for row in ledger}
        assert len(counts)==len(ledger) and counts=={row["rust_path"]:int(row["rust_lines"]) for row in ledger}
        c.stage["source_lines"]=counts
    c.stage["base"]=receipts.validate()
    c.stage["sweeps"]=receipts.verify(identity)
    if not c.standalone:
        from harvest import harvested
        terms=harvested(c.rust)
        assert set(terms)<=set((here/"cases.txt").read_text().splitlines())
        c.stage["test_literals"]=len(terms)
    body=replay.code()
    src=work/"style.lsrk"
    src.write_text(body)
    c.stage=report["rung1"]
    c.stage["sha256"]=hashlib.sha256(body.encode()).hexdigest()
    c.stage["compiler_sha256"]=hashlib.sha256(Path(laser).read_bytes()).hexdigest()
    c.verify(src,"native64")
    run(laser,"build",src,"--release","--lean","--emit-abi",abi,"--static-lib",abi/"libstyle.a","--json")
    if c.standalone:
        c.verify(src,"wasm32")
        run(laser,"build",src,"--release","--lean","--target=wasm32","-o",work/"style.wasm","--json")
        return
    if not c.bench:
        bypass.instrument(abi/"style.rs")
        entry.erase_after_call(abi/"style.rs")
    run("rustc","-O","--edition=2021","--crate-name","laser_style","--crate-type","rlib",
        abi/"style.rs","-Lnative="+str(abi),"-lstatic=style","--out-dir",abi)
    flags=f"-Ldependency={abi} --extern=laser_style={abi}/liblaser_style.rlib"
    env=dict(RUSTFLAGS=flags,RUSTDOCFLAGS=flags)
    ex=prepare("stock")
    prepare("integrated")
    if c.bench:
        samples(env)
        return
    c.stage=report["rung2"]
    compare("stock",None)
    c.stage["overflow"]=counters.matrix(c)
    generated(c.cargo,ex,c.stage,env)
    tests=replay.tests(True)
    path=work/"replay.lsrk"
    path.write_text(body+"\n"+tests)
    c.stage=report["wasm32"]
    c.verify(src,"wasm32")
    for module in ["style","replay"]:
        wasm=work/(module+".wasm")
        stack=["--wasm-ld-arg=-zstack-size=1048576"] if module=="replay" else []
        run(laser,"build",work/(module+".lsrk"),"--release","--lean","--target=wasm32",*stack,"-o",wasm,"--json")
        c.stage[module+"_bytes"]=wasm.stat().st_size
    c.stage["tests"]=json.loads(run("node","oracle/wasm.mjs",work/"replay.wasm"))
    c.stage=report["rung3"]
    compare("integrated",env)
    c.stage["stock"]=suites("stock",None)
    c.stage["overlay"]=suites("integrated",env)
    assert c.stage["stock"]==c.stage["overlay"]
    diagnostics={}
    for folder in ("stock","integrated"):
        exe=target/folder/"release/examples/colors"
        result=subprocess.run([exe],text=True,capture_output=True,check=True)
        diagnostics[folder]=result.stderr.splitlines()
    assert diagnostics["stock"]==diagnostics["integrated"]
    assert len(diagnostics["stock"])==2
    c.stage["diagnostics"]=diagnostics["stock"]
    audit(env)
    c.stage["state"]=state.compare(c,env)
    c.stage=report["rung2"]
    result=writers.mutation_pass(here,body,tests,run,laser,c.arms,work)
    c.stage.update(passed=result["tests"],arms=result["arms"],refused=result["refused"])
    assert result["tests"]==len(report["wasm32"]["tests"])
    print("tests",result["tests"],"mutations",len(result["refused"]),flush=True)


try:
    check()
except Exception as e:
    report["failures"].append(repr(e))
    raise
finally:
    name="build.json" if c.standalone else ("baseline.json" if c.bench else "evidence.json")
    (target/name).write_text(json.dumps(report,indent=2)+"\n")
    print("report",target/name,flush=True)
