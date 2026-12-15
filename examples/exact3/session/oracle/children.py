"""Recheck both entire carrier targets whose child output relies on line starts."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys

sys.path.insert(0,str(Path("checks/oracle").resolve()))
from counts import totals


def rerun(phase):
    assert phase in ("stock","rung3")
    target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"ses_carriers"
    workspace=target/"carrier_oracle"
    source=target/"carriers/adapter"/(phase+"_exact-session.log")
    temp=target.parent/("cs" if phase=="stock" else "ck")
    temp.mkdir(exist_ok=True)
    env=dict(os.environ,CARGO_TARGET_DIR=str(target),TMPDIR=str(temp),
             CARGO_NET_OFFLINE="true",EXACT_SESSION_TEST_PREBUILT="1")
    env.pop("RUST_TEST_THREADS",None)
    result=dict(compiler_pin=env["K_PIN"],rust_pin=env["EXACT3_PIN"],phase=phase,
                command=f"python3 oracle/children.py {phase}",targets={})
    for name in ("tests/notebook.rs","unittests src/lib.rs"):
        match=re.search(r"^\s*Running "+re.escape(name)+r" \(([^)]+)\)",source.read_text(),re.M)
        assert match,name
        exe=(workspace/match[1]).resolve()
        assert exe.is_relative_to(target/"debug") and exe.is_file()
        proc=subprocess.run([exe,"--test-threads=1"],env=env,cwd=workspace/"session",
                            text=True,capture_output=True)
        (temp/(phase+"-"+exe.name+".log")).write_text(proc.stdout+proc.stderr)
        counts=totals(proc.stdout)
        counts.update(exit=proc.returncode,args=["--test-threads=1"],
                      executable=str(exe.relative_to(target)))
        if proc.returncode:
            detail=re.findall(r"\nfailures:\n.*?test result: FAILED[^\n]*",proc.stdout,re.S)
            counts["output"]=("\n".join(detail) or proc.stderr[-2500:]).replace(str(target.parent),"$TARGET")
        result["targets"][name]=counts
        print(name,counts["passed"],counts["failed"],counts["ignored"],flush=True)
    Path("oracle/runs",phase+"_children.json").write_text(json.dumps(result,indent=2)+"\n")
    return any(t["exit"] or not t["passed"] for t in result["targets"].values())


if __name__=="__main__":
    raise SystemExit(int(rerun(sys.argv[1])))
