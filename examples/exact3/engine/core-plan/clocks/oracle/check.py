"""Rebuild private Rust vectors and K, verify fault evidence, and compare the suites."""
from seeds import verify_seeds
from survivors import verify
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
from bounded import run as bounded_run
import sys
from integrate import prepare, integrated
from owners import build_owners, dispatch
from bypass import answers, controls
from mutant import suite
from pins import pins
from replay import source
sys.path.insert(0,str(Path.cwd()))
from bindings.sample import check as binding_tests

root = Path.cwd()
work = Path(os.environ["TMPDIR"]).resolve()
rust = Path(os.environ["RUST_TREE"]).resolve()
tree = work/"tree"
if sys.argv[1:] in (["bench"], ["unicode"]):
    work=work/sys.argv[1].replace("bench","timings")
    work.mkdir(exist_ok=True)
laser = os.environ["LASER"]
ev = dict(**pins(rust,laser), rungs={"1": [], "2": [], "3": []})


def run(rung, *cmd, cwd=work, **info):
    test = cmd[:2]==(laser,"test")
    if test:
        cmd=(*cmd,"--json")
    print(*cmd, flush=True)
    proc = bounded_run(cmd, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                       timeout=5400 if cmd[0]=="cargo" else 300)
    log = proc.stdout
    desc = " ".join(map(str, cmd)).replace(laser, "$LASER").replace(str(root), "$PORT").replace(str(work), "$BUILD")
    item = dict(command=desc, cwd="$TREE" if cwd==tree else "$BUILD", exit=proc.returncode, **info)
    ev["rungs"][str(rung)].append(item)
    match = re.search(r'(\d+)/(\d+) (?:sites Lean-certified|CheckIr sites approved)|LEAN (\d+)/(\d+)', log)
    if match:
        good,total=[int(x) for x in match.groups() if x]
        item.update(approved=good, residual=total-good)
        print(f"Lean approved {good}, residual {total-good}",flush=True)
    match = re.search(r'(\d+)/(\d+) passed', log)
    if match:
        item.update(passed=int(match[1]), total=int(match[2]))
        print(match[0],flush=True)
    if test:
        report=json.loads(log)
        entries=report["entries"]
        assert report["test_report_version"]==2 and report["entry_errors"]==0
        assert [(e["path"],e["status"]) for e in entries]==[(cmd[2],"complete")], log[-500:]
        total=report["passed"]+report["failed"]
        assert total==len(entries[0]["tests"])==info["expected"]
        item.update(passed=report["passed"], total=total, arms=report["arms"])
        if proc.returncode or not report["ok"] or report["failed"]:
            raise RuntimeError(f"{desc} {log[:1500]}")
        print(f'{item["passed"]}/{total} passed',flush=True)
        return log
    expected = info.get("expected")
    if expected and (not match or int(match[2]) != expected or int(match[1]) != expected):
        raise RuntimeError(f"{desc} expected {expected} tests, got {log[-500:]}")
    if proc.returncode:
        print(log[-3000:])
        raise RuntimeError(desc)
    return log


def harness():
    prepare(rust,tree,"oracle",work/"abi")
    data = run(2,"cargo","test","--offline","--locked","-p","exact-core-plan","--lib","cp_clock_",
               "--","--nocapture","--test-threads=1",cwd=tree)
    summary=re.search(r"test result: ok. (\d+) passed; 0 failed",data)
    assert summary, data[-1500:]
    generated={name:dict(inputs=int(count),detail=detail) for name,count,detail in
               re.findall(r"GENERATED (\w+) (\d+) ([^\n]+)",data)}
    assert set(generated)=={"math","text","keys","slots"} and all(r["inputs"]>=1000000 for r in generated.values())
    faults=int(re.search(r"TIMER_ERRORS (\d+)",data)[1])
    assert faults>50
    ev["rungs"]["2"][-1].update(timer_errors=faults)
    print(generated,"timer errors",faults,flush=True)
    rows = "".join(s.split("CLOCK ",1)[1]+"\n" for s in data.splitlines() if "CLOCK " in s)
    assert rows and rows == Path("oracle/vectors.tsv").read_text(), "oracle drift"
    ev["rungs"]["2"][-1].update(passed=int(summary[1]), vectors=len(rows.splitlines()), generated=generated)
    controls(tree,answers(data),ev["rungs"]["2"],rust,work/"abi")
    return rows


def library(impl):
    (work/"clocks.lsrk").write_text(impl)
    run(1, laser, "verify", "clocks.lsrk", "--lean")
    run(1, laser, "build", "clocks.lsrk", "--release","--lean","--emit-abi","abi","--static-lib","abi/libclocks.a")


def bench():
    original = (rust/"engine/core-plan/src/state/timers.rs").read_text()
    start = original.index("pub(super) fn virtual_frame")
    end = original.index("\n}",start)+2
    (work/"bench.rs").write_text("mod reference {\n"+original[start:end]+"\n}\n"+Path("oracle/bench.rs").read_text())
    run(1, "rustc", "--edition=2021", "-O","bench.rs","-Lnative=abi","-lstatic=clocks","-o","bench")
    # wait4 reports only the measured child. macOS reports bytes.
    proc = subprocess.Popen(["./bench"], cwd=work, stdout=subprocess.PIPE, text=True)
    _,status,usage=os.wait4(proc.pid,0)
    proc.returncode=os.waitstatus_to_exitcode(status)
    if proc.returncode:
        raise RuntimeError("benchmark failed")
    print(proc.stdout.read().strip())
    print("peak_rss_kib",usage.ru_maxrss//(1024 if sys.platform=="darwin" else 1))


def release():
    live=(rust/"engine/core-plan/src/live_time.rs").read_text()
    formatter=live[live.index("const FORMATS"):live.index("fn reservation(")]
    date=(rust/"num/src/date.rs").read_text()
    adapter=Path("oracle/adapter/live_time.rs").read_text()
    policy=adapter[adapter.index("fn host_overflow("):adapter.index("fn bits(")]
    (work/"release.rs").write_text(date+"\n"+formatter+policy+Path("oracle/release.rs").read_text())
    for checked in ("no", "yes"):
        for debug in ("no","yes"):
            run(2,"rustc","--edition=2021","-Awarnings","-O","-C","overflow-checks="+checked,
                "-C","debug-assertions="+debug,"release.rs","-Lnative=abi","-lstatic=clocks","-o","release")
            output=run(2,"./release",overflow=checked,debug_assertions=debug)
            count,panics=map(int,re.search(r"(\d+) comparisons passed, (\d+) matching panics",output).groups())
            assert count>0 and (panics>0)==(checked=="yes")
            ev["rungs"]["2"][-1].update(passed=count,panics=panics)
            print(output.strip(),flush=True)


def check():
    impl = source()
    library(dispatch(impl, work))
    if sys.argv[1:]==["unicode"]:
        shutil.copyfile("oracle/unicode.rs", work/"unicode.rs")
        run(2,"rustc","--edition=2021","-O","unicode.rs","-Lnative=abi","-lstatic=clocks","-o","unicode")
        log=run(2,"./unicode")
        ev["rungs"]["2"][-1].update(passed=int(log.split()[0]),observed=log.strip())
        Path("unicode.json").write_text(json.dumps(ev,indent=2)+"\n")
        print(log.strip())
        return
    if sys.argv[1:]==["bench"]:
        bench()
        return
    ev["sampled_mutations"]=verify(json.loads(Path("mutations.json").read_text()),ev)
    ev["targeted_mutations"]=verify_seeds(ev)
    shutil.copyfile("../types.lsrk", work/"types.lsrk")
    build_owners(work,run,laser)
    ev["live_binding_mutations"]=binding_tests(work,run,laser,ev["compiler"])
    shutil.copyfile("oracle/schema.lsrk", work/"schema.lsrk")
    run(1, laser, "test", "schema.lsrk", expected=Path("oracle/schema.lsrk").read_text().count("pub fn test_"))
    loans=Path("oracle/loans.lsrk").read_text()+Path("oracle/guards.lsrk").read_text()
    (work/"loans.lsrk").write_text(impl+loans)
    run(2, laser, "test", "loans.lsrk", expected=loans.count("pub fn test_"))
    release()
    data = harness()
    tests = suite(data)
    count = len(re.findall(r"^pub fn test_cp_clocks_\w+\(", tests, re.M))
    assert count
    joined = impl+tests
    (work/"replay.lsrk").write_text(joined)
    run(2, laser, "test", "replay.lsrk", vectors=len(data.splitlines()), expected=count)
    run(1, laser, "build", "replay.lsrk", "--release", "--lean", "--target=wasm32", "-o","replay.wasm")
    run(2, "node", root/"oracle/wasm.js", "replay.wasm", vectors=len(data.splitlines()), expected=count)
    failures=integrated(ev["rungs"]["3"],rust,tree,work)
    Path("evidence.json").write_text(json.dumps(ev, indent=2)+"\n")
    if failures:
        raise SystemExit("failed integration tests: "+", ".join(failures))


check()
