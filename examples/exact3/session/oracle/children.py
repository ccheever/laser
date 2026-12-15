"""Recheck both entire carrier targets whose child output relies on line starts."""
import hashlib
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


def summaries(target,evidence):
    """Keep package counts from complete libtest targets, including successes."""
    report=json.loads(evidence.read_text())
    if "integrated" not in report:
        return
    result=dict(source_sha256=hashlib.sha256(evidence.read_bytes()).hexdigest(),
                compiler_pin=report["compiler_pin"],rust_pin=report["rust_pin"])
    for phase in ("stock","rung3"):
        result[phase]={}
        for name in ("exact-session","exact-engine-js-carrier"):
            raw=report[phase][name]
            log=target/"carriers/adapter"/(phase+"_"+name+".log")
            transcript=log.read_text(errors="replace")
            counts=totals(transcript)
            if name=="exact-engine-js-carrier":
                # Both cases differed between stock and linked on the
                # previous provider. Retain their actual libtest lines.
                cases=("carrier_work_is_one_build_and_one_runtime_per_login",
                       "the_module_only_entry_runs_without_writer_symbols")
                counts["regression_lines"]=[line for line in transcript.splitlines()
                    if any(line.startswith("test "+case+" ... ") for case in cases)]
            counts["exit"]=raw["exit"]
            counts["command"]=raw["command"]
            # The carrier writer may already exclude filtered children.
            for key in ("passed","failed","ignored"):
                value=counts[key]
                if key in raw:
                    assert raw[key] in (value,value+counts.get("nested",{}).get(key,0)),(phase,name,key)
            result[phase][name]=counts
    out=Path("oracle/runs/carrier_totals.json")
    out.parent.mkdir(parents=True,exist_ok=True)
    out.write_text(json.dumps(result,indent=2)+"\n")


if __name__=="__main__":
    if sys.argv[1]=="totals":
        summaries(Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"ses_carriers",
                  Path("oracle/runs/carriers.json"))
    else:
        raise SystemExit(int(rerun(sys.argv[1])))
