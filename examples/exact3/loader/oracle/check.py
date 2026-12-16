from join import join
from base_snapshot import verify
from provider import source as plan_source
from edges import edges
from witness import witnesses
from rust import artifacts, build_rs, differential
from runtime import coverage
from pathlib import Path
import re, json, os, platform, subprocess, sys, hashlib
d = Path(os.environ["TMPDIR"])

target = Path(os.environ["CARGO_TARGET_DIR"])
laser = os.environ["LASER"]
cc = os.environ.get("CC", "clang")
ar = os.environ.get("AR", "ar")
stack_flags = ["-fstack-usage"] if platform.system()=="Linux" else []
bench = sys.argv[1:] == ["bench"]
def run(*args, cwd=None, refuse=False):
    p = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    if bool(p.returncode) != refuse:
        print(p.stdout[-3000:])
        raise RuntimeError(args)
    return p.stdout
def library(name, paths):
    src=d/f"{name}.lsrk"
    src.write_text(plan_source() if name=="provider" else join(paths))
    if name!="provider": src.write_text(src.read_text().expandtabs(2))
    source=src.read_text()
    missing=set(re.findall(r"\b((?:route_|loc_|rt|num_|loader_|base_|ea_|model_|plan_)\w+)\(",source))-set(re.findall(r"fn (\w+)\(",source))
    assert not missing,missing
    prefix=["--symbol-prefix",name+"_"] if name!="loader" else []
    b=json.loads(run(laser,"build",src,*prefix,"--release","--lean","--target=native64","--emit-abi",d,"--json"))
    w=json.loads(run(laser,"build",src,"--release","--lean","--target=wasm32","-o",d/f"{name}.wasm","--json"))
    run(cc,"-std=c11","-O3","-ffp-contract=off",*stack_flags,"-c",d/f"{name}.c","-o",d/f"{name}.o")
    run(ar,"rcs",d/f"lib{name}.a",d/f"{name}.o")
    return {target:dict(approved=i["lean_approved"],residual=i["lean_total"]-i["lean_approved"],source_sha256=hashlib.sha256(source.encode()).hexdigest()) for target,i in (("native64",b),("wasm32",w)) if i is not None}
def test_report(raw, path, *, mutation=False):
    report=json.loads(raw)
    assert report["test_report_version"]==2 and report["entry_errors"]==0,raw[:500]
    entry,=report["entries"]
    assert entry["path"]==str(path) and entry["status"]=="complete",entry.get("error")
    assert report["ok"] is (not mutation) and report["fuel_exhausted"]==0,raw[:500]
    assert report["passed"]+report["failed"]==len(entry["tests"])>0
    assert sum(t["status"]=="failed" for t in entry["tests"])==report["failed"]
    assert (report["failed"]>0)==mutation
    return report

pending=[]
def challenge(name,base,tests,mutations):
    for old,new in mutations:
        assert base.count(old)==1,old
        bad=d/"mutation.lsrk"
        bad.write_text(base.replace(old,new)+"\n"+tests)
        result=run(laser,"test",bad,"--target=native64","--json",refuse=True)
        print(name,"rejected",old,result[:220])
        test_report(result,bad,mutation=True)

def replay(name, tests, mutations):
    base=(d/f"{name}.lsrk").read_text()
    path=d/f"{name}_tests.lsrk"
    path.write_text(base+"\n"+tests)
    out=run(laser,"test",path,"--target=native64","--json")
    report=test_report(out,path)
    print(name,out[:280])
    (d/f"{name}.json").write_text(out)
    wasm=d/f"{name}_tests.wasm"
    run(laser,"build",path,"--release","--lean","--target=wasm32","--wasm-ld-arg","-zstack-size=524288","-o",wasm)
    assert int(run("node","oracle/wasm.mjs",wasm))==report["passed"]
    pending.append((name,base,tests,mutations))
    return dict(arms=report["arms"]+["wasm32"],tests=report["passed"],generated=tests.count("pub fn test_"),vectors_sha256=hashlib.sha256(tests.encode()).hexdigest(),refused=mutations)
base_files=verify()
lib=library("loader",Path("modules").read_text().split())
if not bench:
    paths_lib=library("launch",Path("launch_modules").read_text().split())
    provider=library("provider",None)
    wasm_plan=json.loads(run("node","oracle/wasm_plan.mjs",d))
    print("Wasm plan",wasm_plan)
if sys.argv[1:]==["build"]:
    print(lib,paths_lib,provider)
    sys.exit()
rust = Path(os.environ["RUST_TREE"])
deps=artifacts(rust)
if bench:
    run(cc,"-std=c11","-O2","-c","oracle/peak.c","-o",d/"peak.o")
    build_rs("bench",deps,"-L",f"native={d}","-lstatic=loader",f"-Clink-arg={d}/peak.o")
    print(run(d/"bench"))
    sys.exit()
build_rs("vectors",deps)
tests=Path("oracle/boundaries/core.lsrk").read_text()+Path("oracle/round.lsrk").read_text()+run(d/"vectors")+edges()+Path("oracle/boundaries/debug.lsrk").read_text()
for suite in ("query","terms","derive"):
    tests+=Path(f"oracle/boundaries/{suite}.lsrk").read_text()
scenarios=run("python3","oracle/stock.py")
launch,body=scenarios.split("// MAIN\n")
launch=Path("oracle/expected.lsrk").read_text()+launch.split("// LAUNCH\n")[1]
tests+=Path("oracle/leases.lsrk").read_text()+Path("oracle/traffic.lsrk").read_text()+body+Path("oracle/history.lsrk").read_text()
(d/"vectors.lsrk").write_text(tests)
def commit(value):
    if not re.fullmatch("[0-9a-f]{40}",value):
        raise ValueError(f"Invalid commit {value}")
    return value

exact=run("git","rev-parse","HEAD",cwd=rust).strip() if (rust/".git").exists() else os.environ["EXACT3_PIN"]
ev={"exact3":commit(exact),
    "laser":commit(os.environ.get("K_PIN") or os.environ["LASER_PIN"]),
    "rustc":run("rustc","--version").strip(),
    "compiler_sha256":hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
    "host":platform.platform(),
    "rung1":{"base":base_files,"commands":["laser build loader.lsrk --release --lean --target=native64 --emit-abi TMPDIR --json",
                         "laser build launch.lsrk --symbol-prefix launch_ --release --lean --target=native64 --emit-abi TMPDIR --json",
                         "laser build provider.lsrk --symbol-prefix provider_ --release --lean --target=native64 --emit-abi TMPDIR --json",
                         "laser build NAME.lsrk --release --lean --target=wasm32 -o NAME.wasm --json (loader, launch, provider)",
                         "node oracle/wasm_plan.mjs TMPDIR",
                         " ".join(["CC -std=c11 -O3 -ffp-contract=off",*stack_flags,"-c NAME.c -o NAME.o"]),
                         "AR rcs libNAME.a NAME.o"],
             "loader":lib,"launch":paths_lib,"plan_decoder":provider,
             "plan_wasm32":wasm_plan}}
ev["rung2"]={
    "commands":["cargo build --offline --locked --release --lib -p exact-loader --message-format=json -j 1",
                "oracle/rust.py differential (rustc oracle/unicode.rs and oracle/parsers.rs with Cargo artifacts and libloader.a)",
                "python3 oracle/witness.py",
                "rustc --edition=2021 -O -Cpanic=abort -Clto=thin -Ccodegen-units=1 oracle/vectors.rs (linked to exact_loader)",
                "python3 oracle/stock.py (cargo run --offline --locked -j 1 -p exact-loader --example scenarios)",
                "laser test NAME_tests.lsrk --target=native64 --json",
                "laser build NAME_tests.lsrk --release --lean --target=wasm32 --wasm-ld-arg -zstack-size=524288 -o NAME_tests.wasm",
                "node oracle/wasm.mjs NAME_tests.wasm",
                "laser test mutation.lsrk --target=native64 --json"],
    "parser_differential":differential(rust,deps),
    "loader":replay("loader",tests.expandtabs(2),[
        ('pat: b"mutation"', 'pat: b"mutAtion"'),
        ("if op==38:", "if op==88:"),
        ("if index[placeholders+i]!=0", "if index[placeholders+i]==0"),
        ("now-at<book[p+6]","now-at<=book[p+6]"),
        ("if g[p+3]!=0: return EA_CONSUMED","if g[p+3]!=0: return EA_QUEUED"),
        ("if settle or h[0]<now","if true"),
        ("if index>=cutoff","if index>cutoff"),
        ("if due<=now","if due<now"),
        ("rows[chosen+8]+=1","rows[chosen+8]+=2"),
        ("if clear or loader_ci","if true or loader_ci"),
        ("dst[16]=as_u8(count)","dst[16]=0"),
        ("read_u64_le(0)","read_u64_le(1)"),
        ("base_sha256(s: data",'base_sha256(s: b""'),
        ("if g[p+10]!=0 or g[p+7]!=0: return 1","if g[p+10]>1 or g[p+7]!=0: return 1"),
        ("value: payload, width: 4","value: payload-1, width: 4"),
        ("if stage<=1 or stage==7","if stage<=1"),
        ("records[dst+3]=records[src+3]-bytes","records[dst+3]=records[src+3]"),
        ("if c[2]==c[1]: c[4]=6","if c[2]>c[1]: c[4]=6")]),
    "launch":replay("launch",launch.expandtabs(2),[
        ("(c>=48 and c<=57) or c==45 or c==46 or c==95 or c==126","(c>=48 and c<=57) or c==45 or c==46 or c==95 or c==47"),
        ("if nodes[gate]!=1 or nodes[gate+1]!=1","if true")])}
def integration(which):
    w=d/which
    print("Harvesting",which)
    log=run("python3","oracle/harvest.py",which)
    (w/"harvest.log").write_text(log)
    print(log.splitlines()[-1])
    traces=json.loads((w/"trace.json").read_text())
    assert traces
    # The observer restores the original tests before the actual gate.
    for rel in [*Path(rust/"loader").glob("src/*tests.rs"), *Path(rust/"loader").glob("tests/*.rs")]:
        assert rel.read_bytes()==(w/rel.relative_to(rust)).read_bytes()
    for file in ("exls","launch"):
        fixture=(rust/f"loader/src/{file}.rs").read_text().split("mod tests {")[1]
        assert (w/f"loader/src/{file}.rs").read_text().endswith(fixture)
    results={}
    for pkg,extra in (("exact-loader",["--include-ignored"]),("exact-apple-inputs",[])):
        args=["cargo","test","--offline","--locked","-j","1","-p",pkg,"--","--test-threads=2",*extra]
        log=run(*args,cwd=w)
        (w/(pkg+".log")).write_text(log)
        passed=re.findall(r"^test (.*?) (?:- should panic )?\.\.\. ok$",log,re.M)
        ignored=re.findall(r"^test (.*?) \.\.\. ignored",log,re.M)
        print(which,pkg,len(passed),"passed,",len(ignored),"ignored")
        if pkg=="exact-loader":
            assert sorted(passed)==sorted(traces)
        assert passed
        results[pkg]=dict(command=" ".join(args),passed=len(passed),cases=sorted(passed),ignored=sorted(ignored))
    probe=["cargo","test","--offline","--locked","-j","1","-p","exact-apple-inputs","--lib","--","--ignored","--test-threads=2"]
    extra=subprocess.run(probe,cwd=w,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    report=extra.stdout
    (w/"ignored.log").write_text(report)
    failed=re.findall(r"^test (.*?) \.\.\. FAILED$",report,re.M)
    passed=re.findall(r"^test (.*?) \.\.\. ok$",report,re.M)
    assert sorted(passed+failed)==results["exact-apple-inputs"]["ignored"],report[-1500:]
    assert bool(extra.returncode)==bool(failed)
    errors=report.split("panicked at ")[1:]
    errors=[part.split("\nnote:")[0] for part in errors]
    if failed:
        print(which,"ignored dependent probe FAILED",errors)
        assert all("legacy_wake_refusal" in name for name in failed) and len(errors)==len(failed)
    results["ignored_probe"]=dict(command=" ".join(probe),failed=failed,passed=passed,output=errors)
    return traces,results

stock,reference=integration("stock")
run("python3","oracle/workspace.py")
observed,actual=integration("integrated")
assert reference==actual,(reference,actual)
different=[case for case in stock if stock[case]!=observed[case]]
assert not different,different
for case in stock:
    assert (d/"stock/trace"/case).read_bytes()==(d/"integrated/trace"/case).read_bytes()
assert stock==json.loads(Path("oracle/traces.json").read_text()),"stock observations changed"
ev["rung3"]={"commands":["python3 oracle/harvest.py stock","python3 oracle/workspace.py",
                        "python3 oracle/harvest.py integrated"],
             "stock":reference,"integrated":actual,
             "matching_trace_files":len(stock),"observations":sum(v[0] for v in stock.values()),
             "only_test_marker":[k for k,v in stock.items() if not v[0]]}
bodies=coverage(d/"integrated/entries.log")
missed={p:v["missed"] for p,v in bodies.items() if v["missed"]}
print("K body entries",sum(len(v["called"]) for v in bodies.values()),"missing",missed)
ev["rung3"]["functions"]=bodies
assert not missed, missed
answers=(d/"stock/refusals.log").read_bytes()
assert answers==(d/"integrated/refusals.log").read_bytes()
assert answers
ev["rung3"]["refusals"]={"count":len(answers.splitlines()),"sha256":hashlib.sha256(answers).hexdigest()}
from runtime import bypasses
ev["rung3"]["rejected_bypasses"]=bypasses(d/"integrated/sites.log")
ev["rung2"]["audit_mutations"]=witnesses()
for task in pending:
    challenge(*task)
(d/"evidence.json").write_text(json.dumps(ev,indent=2)+"\n")
print("Evidence",d/"evidence.json")
