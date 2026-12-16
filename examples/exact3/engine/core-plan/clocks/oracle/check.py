"""One rebuild of private Rust vectors, K, mutations and the integrated Rust tests."""
from concurrent.futures import ThreadPoolExecutor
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

root = Path.cwd()
work = Path(os.environ["TMPDIR"]).resolve()
rust = Path(os.environ["RUST_TREE"]).resolve()
tree = work/"tree"
if sys.argv[1:] in (["bench"], ["unicode"]):
    work=work/sys.argv[1].replace("bench","timings")
    work.mkdir(exist_ok=True)
laser = os.environ["LASER"]
ev = dict(**pins(rust,laser), rungs={"1": [], "2": [], "3": []})


def run(rung, *cmd, cwd=work, refuse=False, **info):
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
        if refuse:
            item["refused"]=not report["ok"] and proc.returncode==1 and report["failed"]>0
            item["failed_tests"]=[t["name"] for t in entries[0]["tests"] if t["status"]=="failed"]
            assert item["refused"] and item["failed_tests"], desc
        elif proc.returncode or not report["ok"] or report["failed"]:
            raise RuntimeError(f"{desc} {log[:1500]}")
        print(f'{item["passed"]}/{total} passed',flush=True)
        return log
    expected = info.get("expected")
    if expected and (not match or int(match[2]) != expected or (not refuse and int(match[1]) != expected)):
        raise RuntimeError(f"{desc} expected {expected} tests, got {log[-500:]}")
    if refuse:
        item["refused"] = bool(proc.returncode and match and int(match[1]) < int(match[2]))
    if (refuse and not item["refused"]) or (not refuse and proc.returncode):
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
    print(generated,flush=True)
    rows = "".join(s.split("CLOCK ",1)[1]+"\n" for s in data.splitlines() if "CLOCK " in s)
    assert rows and rows == Path("oracle/vectors.tsv").read_text(), "oracle drift"
    ev["rungs"]["2"][-1].update(passed=int(summary[1]), vectors=len(rows.splitlines()), generated=generated)
    prepare(rust,tree,"probe",work/"abi")
    controls(tree,answers(data),ev["rungs"]["2"])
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
    (work/"release.rs").write_text(date+"\n"+formatter+Path("oracle/release.rs").read_text())
    run(2,"rustc","--edition=2021","-Awarnings","-O","release.rs","-Lnative=abi","-lstatic=clocks","-o","release")
    output=run(2,"./release")
    count=int(re.search(r"(\d+) release comparisons passed",output)[1])
    assert count>0
    ev["rungs"]["2"][-1].update(passed=count)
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
    shutil.copyfile("../types.lsrk", work/"types.lsrk")
    build_owners(work,run,laser)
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
    seeds = {
        "gate selection": ("gate_tag==3 and gate_bits==1", "gate_tag==3 and gate_bits==0"),
        "invoke restore": ("frame[3]=frame[1]", "frame[3]=0"),
        "prune": ("if not live:\n\t\t\tif not cp_clocks_erase", "if live:\n\t\t\tif not cp_clocks_erase"),
        "retired generation": ("if not live:\n\t\treturn cp_live_times_write", "if live:\n\t\treturn cp_live_times_write"),
        "publish": ("if effects[0]!=0: return 11", "if effects[0]==0: return 11"),
        "frame order": ("*1000.0/60.0", "*(1000.0/60.0)"),
        "key zero": ("f64_from_bits(bits)==0.0", "f64_from_bits(bits)!=0.0"),
        "rearm phase": ("var next=done+interval", "var next=done-interval"),
        "wait priority": ("rows[p+2]!=4", "rows[p+2]==4"),
        "gate change": ("next=change", "next=now"),
        "instant bound": ("dt<=253402300799999.0", "dt<253402300799999.0"),
        "midnight": ("rem>=86400000.0", "rem>86400000.0"),
        "width": ("c=48+digit", "c=49+digit"),
        "relative deadline": ("u32_to_f64(lo-1)", "u32_to_f64(lo)"),
        "due equality": ("f64_from_bits(rows[p+7])<=at", "f64_from_bits(rows[p+7])<at"),
        "unordered deadline": ("not (f64_from_bits(rows[p+7])<=at)", "f64_from_bits(rows[p+7])>at"),
        "epoch": ("cp_clocks_changed(x: a[0], y: b[0]) or ", ""),
        "offset": ("cp_clocks_changed(x: a[1], y: b[1]) or ", ""),
        "NaN payload": ("return a==a or b==b", "return true"),
        "NaN minimum": ("best!=best or ", ""),
        "signed minimum": ("rows[p+7]>due[0]", "rows[p+7]<due[0]"),
        "sticky bit": ("(k>>1)|(k&1)", "k>>1"),
        "overflow weekday": ("(days+%4)%7", "(days%7+4)%7"),
        "prefix": ("changed and not prefix", "changed"),
        "shape growth": ("shape>rows[p+10]", "shape>=rows[p+10]"),
        "unreserved tag clear": ("if rows[p+9]!=0:\n\t\t\t\tlet _=cp_clocks_emit", "if true:\n\t\t\t\tlet _=cp_clocks_emit"),
        "lost reservation": ("if rows[p+9]!=0:\n\t\t\t\tlet _=cp_clocks_emit", "if false:\n\t\t\t\tlet _=cp_clocks_emit"),
        "exact context buffer": ("+1>as_u64(text.len)", "+1>=as_u64(text.len)"),
        "tag loss": ("if rows[p+1]==0:", "if rows[p+1]!=0:"),
        "context chunk": ("not a.eq_at(0,b)", "false"),
        "boot diagnostic": ('b"timer boot: "', 'b"timer Boot: "'),
        "direct subscription": ("if ids[i]==id: return i", "if ids[i]!=id: return i"),
        "presence": ("rows[p+8]!=0", "rows[p+8]==0"),
    }
    with ThreadPoolExecutor(max_workers=1) as pool:
        integration = pool.submit(integrated,ev["rungs"]["3"],rust,tree,work)
        mutations(seeds,impl,tests,count)
        failures=integration.result()
    Path("evidence.json").write_text(json.dumps(ev, indent=2)+"\n")
    if failures:
        raise SystemExit("failed integration tests: "+", ".join(failures))


def mutations(seeds,impl,tests,count):
    for name,(old,new) in seeds.items():
        assert impl.count(old)==1, name
        (work/"mut.lsrk").write_text(impl.replace(old,new)+tests)
        run(2, laser, "test", "mut.lsrk", refuse=True, seed=name, expected=count)


check()
