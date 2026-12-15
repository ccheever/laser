"""Run the unedited Cargo integration targets beyond the six assigned rows."""
from adapter import overlay
import json
import hashlib
from pathlib import Path
import os
import re
import subprocess

def run():
    overlay.install()
    command=["--test","*","--no-fail-fast","--","--test-threads=1"]
    result=overlay.test("exact-apple-tool",command,"all-targets.log")
    publish(result)

def totals(log):
    # Some suites run one test again with a smaller OS limit. Cargo
    # reports the outer suite last, after any nested test summaries.
    parts=re.split(r"^ +Running tests/(\S+) \(",log,flags=re.M)
    targets={}
    for name,body in zip(parts[1::2],parts[2::2]):
        summaries=re.findall(r"^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; \d+ measured; (\d+) filtered out",body,re.M)
        assert name not in targets,name
        targets[name]=dict(zip(("passed","failed","ignored","filtered"),map(int,summaries[-1]))) if summaries else {}
    return targets

def publish(result,baseline=False):
    filename="baseline-targets.log" if baseline else "all-targets.log"
    log=(overlay.work/filename).read_text()
    targets=totals(log)
    result["targets"]=targets
    result["suites"]=len(targets)
    for key in ("passed","failed","ignored","filtered"):
        result[key]=sum(row.get(key,0) for row in targets.values())
    result["command"]=result["command"].replace("--test *","--test '*'")
    result.setdefault("compiler",os.environ["K_PIN"])
    if not baseline:
        result["archive_sha256"]=hashlib.sha256((overlay.work/"libdiag.a").read_bytes()).hexdigest()
        result["bindings_sha256"]=hashlib.sha256((overlay.work/"abi/diagnostics.rs").read_bytes()).hexdigest()
    result["exact3"]=os.environ["EXACT3_PIN"]
    result["rustc"]=subprocess.check_output(["rustc","--version"],text=True).strip()
    result["failures"]=list(dict.fromkeys(result.get("failures",[])))
    failures={s.removeprefix("test ").removesuffix(" ... FAILED") for s in result["failures"]}
    result["panics"]=[line[:1200] for name,line in re.findall(
        r"thread '([^']+)' [^\n]*panicked at [^\n]+:\n([^\n]+)",log) if name in failures]
    result["errors"]=re.findall(r"^Error: (.{1,1200})",log,re.M)
    # Keep diagnostics reproducible without embedding checkout paths.
    for key in ("errors","panics"):
        result[key]=[line.replace(str(overlay.tree)+"/","") for line in result[key]]
    if "summary" in result:
        summary=re.search(r"^error: \d+ targets failed:.*",log,re.M|re.S)
        result["summary"]=summary[0] if summary else "\n".join(result["failures"])
    path=Path("baseline.json" if baseline else "integration.json")
    path.write_text(json.dumps(result,indent=2)+"\n")
    print({k:result[k] for k in ("suites","passed","failed","ignored","filtered")},flush=True)
    if result["status"] or not targets or not all(targets.values()) or result["failed"]:
        raise SystemExit(f"Cargo integration tests failed. See {path} and {filename}.")

def reference():
    # Called after workspace() restored all production sources and removed
    # the build script. Keep the integration tests unchanged on both runs.
    tests=json.loads(Path("integration.json").read_text())["targets"]
    names=[path for path,row in tests.items() if not row or row["failed"]]
    if not names:
        print("No failing integration targets to compare.")
        return
    for name in ("failure.rs","lib.rs","main.rs","selection.rs"):
        assert (overlay.reference/name).read_bytes()==(overlay.tool/"src"/name).read_bytes()
    assert not (overlay.tool/"build.rs").exists()
    command=[]
    for path in names:
        assert re.fullmatch(r"[A-Za-z0-9_]+\.rs",path)
        assert (overlay.reference.parent/"tests"/path).read_bytes()==(overlay.tool/"tests"/path).read_bytes()
        command.extend(["--test",Path(path).stem])
    command.extend(["--no-fail-fast","--","--test-threads=1"])
    result=overlay.test("exact-apple-tool",command,"baseline-targets.log")
    publish(result,baseline=True)
