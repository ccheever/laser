"""Account for the selected tests and keep partial host evidence separate."""
from pathlib import Path
import csv, hashlib, json, os, re, subprocess, sys

def inventory(rust):
    rows=list(csv.DictReader(Path("coverage.csv").open()))
    paths={str(r.relative_to(rust)) for r in (rust/"apple/tool/tests/typography").glob("*.rs")}
    assert len(rows)==len(paths) and {r["rust_path"] for r in rows}==paths
    result={}
    for row in rows:
        src=(rust/row["rust_path"]).read_bytes()
        assert len(src.splitlines())==int(row["rust_lines"])
        assert all(Path(name).is_file() for name in row["k_paths"].split())
        result[row["rust_path"]]=dict(lines=len(src.splitlines()),sha256=hashlib.sha256(src).hexdigest(),
                                      tests=src.count(b"#[test]"),ignored=src.count(b"#[ignore"))
    return result

def stock(rust,run,cargo):
    args=cargo+["--","--test-threads=1","typography::","ink::","paragraph::","spacing::","multiline::","recycled_label::"]
    out=run(args,rust)
    match=re.search(r"test result: ok. (\d+) passed; (\d+) failed; (\d+) ignored;",out)
    assert match and int(match[1])>0
    names=re.findall(r"^test (\S+) \.\.\. ok$",out,re.M)
    assert len(names)==int(match[1])
    return dict(command=" ".join(args),passed=len(names),failed=int(match[2]),ignored=int(match[3]),cases=names)

def host(mode,work):
    failures=[]
    def task(args):
        p=subprocess.run([sys.executable,"-B",*args])
        if p.returncode: failures.append(args)
    if mode==["full"]:
        task(["oracle/join.py"])
        if sys.platform=="darwin":
            task(["oracle/probes.py"])
            task(["oracle/adapter/linked.py"])
            if (work/"linked/stock.log").exists():
                task(["oracle/adapter/isolate.py"])
                task(["oracle/adapter/device.py"])
        else: return dict(skipped="macOS AppKit and iOS SDK"),failures
    # These experiments are not coverage gates for the partial K rows.
    report=dict(claimed=False,command="./check.sh full",ran_this_check=mode==["full"])
    for name in ["join","swift","integration","isolation","device"]:
        p=Path("oracle/"+name+".json")
        if p.exists():
            data=json.loads(p.read_text())
            if name=="swift":
                data=dict(sdk=data.get("sdk"),command=data.get("command"),compiled=sum(r["exit"]==0 for r in data.get("results",[])),
                          failed=sum(r["exit"]!=0 for r in data.get("results",[])))
            report[name]=data
    return report,failures
