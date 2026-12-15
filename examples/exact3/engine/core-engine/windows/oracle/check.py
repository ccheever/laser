"""Build in scratch. A refused mutation must fail a value assertion."""
from pathlib import Path
import hashlib
import json
import os
import platform
import shutil
import re
from collections import Counter
import subprocess
import sys

tmp = Path(os.environ["TMPDIR"]).resolve()
tree = Path(os.environ["RUST_TREE"]).resolve()
laser = os.environ["LASER"]
abi = tmp / "abi"
mode = sys.argv[1] if len(sys.argv)>1 else "check"
app = tree / "engine/core-engine/src/app.rs"
cases = tree / "engine/core-engine/tests/multi_window_1212.rs"


def run(*args, cwd=None, reject=False):
    p = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if reject:
        assert p.returncode and "FAIL test_ce_" in p.stdout and "3-arm parity" in p.stdout, p.stdout[-1200:]
    elif p.returncode:
        print(p.stdout, flush=True)
        p.check_returncode()
    return p.stdout.strip()


def files_audit(source):
    names = re.findall(r"^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)",source,re.M)
    assert len(names)==len(set(names)),Counter(names).most_common(5)
    for routine in re.split(r"^(?:pub )?fn ",source,flags=re.M):
        arrays=re.findall(r"FixedArray\[[uif](\d+),\s*(\d+)\]",routine)
        assert sum(int(width)*int(length)//8 for width,length in arrays)<8192

def build(source):
    src = tmp / "windows.lsrk"
    files_audit(source)
    src.write_text(source)
    stats = {}
    for arch in ("native64", "wasm32"):
        flags = ["--lean", "--target="+arch]
        data = json.loads(run(laser, "verify", src, *flags, "--json"))
        assert data["ok"] and data["lean_certify_ok"] and data["verification_mode"] == "lean4"
        ok = data["lean_approved_sites"]
        stats[arch] = dict(approved=ok, residual=data["lean_total_sites"]-ok)
        opts = ["--emit-abi", abi, "--static-lib", abi/"libwindows.a"] if arch=="native64" else ["-o", tmp/"windows.wasm"]
        run(laser, "build", src, *flags, "--release", *opts)
    return dict(sites=stats, commands=["laser verify windows.lsrk --lean --target=ARCH --json",
                "laser build windows.lsrk --lean --target=ARCH --release (native ABI archive or wasm)"])


def wake():
    # Compile the exact source section in the same module for access to the
    # private atomic. Both timed branches sample it with Acquire.
    text = app.read_text()
    src = tmp/"wake.rs"
    src.write_text(text[text.index("use std::sync::atomic"):text.index("#[derive(Clone, Debug)]")]
                   + Path("oracle/wake.rs").read_text())
    os.environ["CE_BINDINGS"] = str(abi/"windows.rs")
    run("rustc", "--edition=2021", "-O", src, "-L", abi, "-lstatic=windows", "-o", tmp/"wake")
    if mode == "bench":
        with subprocess.Popen([tmp/"wake","bench"]) as proc:
            _,status,usage=os.wait4(proc.pid,0)
            proc.returncode=os.waitstatus_to_exitcode(status)
            assert proc.returncode==0
            print("Combined process peak RSS (host ru_maxrss)",usage.ru_maxrss)
        return
    out = run(tmp/"wake")
    assert out == Path("oracle/wake.txt").read_text().strip()


def wake_cases():
    body = ["@export_abi", "fn test_ce_windows_wake() -> bool:",
            "\tvar closed=ce_window_waker_new()", "\tvar n: u32=0"]
    for line in Path("oracle/wake.txt").read_text().splitlines():
        action, state, n = line.split()
        body.append("\tclosed=ce_window_waker_close()" if action=="close" else
                    "\tif ce_window_waker_wake(closed): n+=1")
        body.append(f"\tif ce_window_waker_is_closed(closed)!={state} or n!={n}: return false")
    return "\n".join(body+["\treturn closed==1", ""])


def replay(source, tests):
    path = tmp / "replay.lsrk"
    files_audit(source+"\n"+tests)
    path.write_text(source+"\n"+tests)
    answer = run(laser, "test", path)
    print(answer[-260:], flush=True)
    n, total = map(int, re.search(r"(\d+)/(\d+) passed", answer).groups())
    assert n == total and n > 0 and "3-arm parity" in answer
    wasm = tmp / "replay.wasm"
    run(laser, "build", path, "--lean", "--target=wasm32", "--release", "-o", wasm)
    assert int(run("node", "oracle/wasm_test.js", wasm)) == n
    return dict(commands=["rustc -O wake.rs (unmodified WindowWaker excerpt)", "wake",
                "laser test replay.lsrk", "laser build replay.lsrk --lean --release --target=wasm32 -o replay.wasm",
                "node oracle/wasm_test.js replay.wasm", "laser test per seeded mutation"],
                tests=n, wasm=n, arms=["optimized","forced ASan/UBSan","Pilot"], refused=[])


def route(source):
    path=tmp/"route.lsrk"
    files_audit(source)
    path.write_text(source)
    result=run(laser,"build",path,"--lean","--release","--emit-abi",abi,"--static-lib",abi/"libroute_k.a")
    counts=re.search(r"(\d+)/(\d+) CheckIr sites approved",result)
    approved,total=map(int,counts.groups())
    return dict(command="laser build route.lsrk --lean --release --emit-abi abi --static-lib abi/libroute_k.a",
                approved=approved,residual=total-approved)


def regression():
    env=dict(os.environ,ROUTE_BINDINGS=str(abi/"route.rs"))
    subprocess.run(["rustc","--edition=2021","oracle/route_regressions.rs","-L",abi,
                    "-lstatic=route_k","-o",tmp/"route_regressions"],env=env,check=True)
    run(tmp/"route_regressions")
    return len(Path("oracle/route_regressions.tsv").read_text().splitlines())

def differential():
    link=json.loads((tmp/"link.json").read_text())
    env=dict(os.environ,WINDOW_BINDINGS=str(abi/"windows.rs"))
    for name in ["scale","stress"]:
        subprocess.run(["rustc","-O","--edition=2021","-Awarnings",f"oracle/{name}.rs",
                        *link,"-L",abi,"-lstatic=windows","-o",tmp/name],env=env,check=True)
        output=run(tmp/name)
        print(name,output,flush=True)
        (tmp/(name+".txt")).write_text(output+"\n")
    counts=json.loads(output)
    assert counts[0]>=1000000 and counts[1:3]==[0,0] and all(counts[3:])
    return dict(seed=1212,inputs=sum(counts),encoded=counts[0],magic=counts[3],
                truncated=counts[4],utf8=counts[5],trailing=counts[6])

def main():
    import build as files, replay as vectors, harvest, integrate, faults
    if mode not in ("bench","check"):
        raise SystemExit("usage: check.sh [bench]")
    compiler=os.environ["K_PIN"]
    files.check_dependencies()
    source=files.implementation()
    one=build(source)
    wake()
    if mode=="bench":
        return
    tests=wake_cases()+"\n"+vectors.generate()
    two=replay(source,tests)
    two["protocol_traces"]=tests.count("fn test_ce_windows_effect_")
    one["exact_route"]=route(files.routing())
    two["unchecked_routes"]=regression()
    saved=os.environ["CARGO_TARGET_DIR"]
    os.environ["CARGO_TARGET_DIR"]=os.getenv("CE_STOCK_TARGET",str(tmp/"stock-target"))
    actual,two["stock"]=harvest.from_cargo(tmp,tree,cases)
    (tmp/"vectors.tsv").write_text(actual)
    assert actual==Path("oracle/vectors.tsv").read_text(), "Rust vectors changed"
    two["vectors"]=dict(Counter(row.split("\t")[0] for row in actual.splitlines()))
    two["commands"]+=["rustc --edition=2021 reference.rs (stock Cargo artifact paths)", "reference"]
    two["generated"]=differential()
    two["commands"]+=["rustc --edition=2021 oracle/route_regressions.rs + route_k and run",
                      "rustc -O --edition=2021 oracle/{scale,stress}.rs + stock Cargo artifacts + windows and run both"]
    stock=integrate.cargo(tmp,tree,"stock_contract","-p","exact-core-engine","--test","contract")
    stock_oracle=None
    if stock["exit"]:
        integrate.check_fixture(stock)
        # With no Lake in either search location, reproduce the oracle
        # prerequisite failure without building in the stock Lean project.
        if not shutil.which("lake") and not (Path.home()/".elan/bin/lake").is_file():
            stock_oracle=integrate.cargo(tmp,tree,"stock_oracle","-p","exact-core-engine","--test","oracle")
    os.environ["CARGO_TARGET_DIR"]=saved
    two["refused"]=faults.run(sys.modules[__name__])
    import sampling
    two["kmutate"]=sampling.sample(tmp)
    three=integrate.verify(tmp,tree,abi)
    three["stock_contract"]=stock
    if stock_oracle is not None:
        three["stock_oracle"]=stock_oracle
    assert three["passed"]==(stock["exit"]==0)
    assert compiler==os.environ["LASER_PIN"]
    evidence=dict(host=platform.platform(),rustc=run("rustc","--version"),compiler=compiler,
                  exact3=os.environ["EXACT3_PIN"],
                  sha256={f.name:hashlib.sha256(f.read_bytes()).hexdigest() for f in
                          (app,cases,Path(laser),tmp/"windows.lsrk",tmp/"replay.lsrk",tmp/"route.lsrk",tmp/"vectors.tsv",tmp/"mutations.tsv")},
                  rungs={1:one,2:two,3:three})
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
    if not three["passed"]:
        # Keep diagnostics in evidence even if another target also fails.
        for name in ("crate","other_targets","doc"):
            if three[name]["exit"]:
                print("Rung 3 failure",name,three[name]["diagnostic"],flush=True)
        sys.exit(1)


if __name__=="__main__":
    main()
