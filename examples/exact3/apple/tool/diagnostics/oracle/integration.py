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
    log=(overlay.work/"all-targets.log").read_text()
    result["targets"]=re.findall(r"^\s*Running tests/(\S+) \(",log,re.M)
    result["compiler"]=os.environ["K_PIN"]
    result["exact3"]=os.environ["EXACT3_PIN"]
    result["rustc"]=subprocess.check_output(["rustc","--version"],text=True).strip()
    Path("integration.json").write_text(json.dumps(result,indent=2)+"\n")
    if result["status"] or not result["targets"]:
        raise SystemExit("Cargo integration tests failed. See integration.json and all-targets.log.")
