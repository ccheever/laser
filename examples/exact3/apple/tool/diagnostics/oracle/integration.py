"""Run the unedited Cargo integration targets beyond the six assigned rows."""
from adapter import overlay
import json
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

def publish(result):
    log=(overlay.work/"all-targets.log").read_text()
    targets=totals(log)
    result["targets"]=targets
    result["suites"]=len(targets)
    for key in ("passed","failed","ignored","filtered"):
        result[key]=sum(row.get(key,0) for row in targets.values())
    result["command"]=result["command"].replace("--test *","--test '*'")
    result["compiler"]=os.environ["K_PIN"]
    result["exact3"]=os.environ["EXACT3_PIN"]
    result["rustc"]=subprocess.check_output(["rustc","--version"],text=True).strip()
    Path("integration.json").write_text(json.dumps(result,indent=2)+"\n")
    if result["status"] or not targets or not all(targets.values()) or result["failed"]:
        raise SystemExit("Cargo integration tests failed. See integration.json and all-targets.log.")
