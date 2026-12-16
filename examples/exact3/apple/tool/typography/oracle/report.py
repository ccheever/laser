"""Account for the selected tests and keep partial host evidence separate."""
from pathlib import Path
import csv, hashlib, json, os, re, subprocess, sys

def inventory(rust):
    rows=list(csv.DictReader(Path("coverage.csv").open()))
    paths={str(r.relative_to(rust)) for r in (rust/"apple/tool/tests/typography").glob("*.rs")}
    assert len(rows)==len(paths) and {r["rust_path"] for r in rows}==paths
    # Check the entire port, including the lead's rollup, for duplicates.
    found={p:[] for p in paths}
    base=Path("../../..").resolve()
    for file in base.rglob("coverage.csv"):
        with file.open(encoding="utf-8-sig") as table:
            for row in csv.reader(table):
                if row and row[0] in found: found[row[0]].append(str(file.relative_to(base)))
    for path,owners in found.items():
        assert owners==[str(Path("coverage.csv").resolve().relative_to(base))],(path,owners)
    result={}
    for row in rows:
        src=(rust/row["rust_path"]).read_bytes()
        assert src.count(b"\n")==int(row["rust_lines"])
        assert all(Path(name).is_file() for name in row["k_paths"].split())
        result[row["rust_path"]]=dict(lines=src.count(b"\n"),sha256=hashlib.sha256(src).hexdigest(),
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
    destination=Path(os.environ["TYPO_OUT"])
    report=dict(claimed=False,command="./check.sh full",ran_this_check=mode==["full"])
    failures=[]
    if mode!=["full"]:
        report["skipped"]="supplemental join, Swift, selection overlay and device checks require full mode"
        return report,failures
    scripts={"join":"join","swift":"probes","integration":"adapter/linked",
             "isolation":"adapter/isolate","device":"adapter/device"}
    for name,driver in scripts.items():
        if sys.platform!="darwin" and name!="join":
            report[name]=dict(skipped="requires macOS AppKit or the Apple SDK")
            continue
        target=destination/(name+".json")
        if target.exists(): target.unlink()
        p=subprocess.run([sys.executable,"-B","oracle/"+driver+".py"])
        if p.returncode or not target.exists(): failures.append(name)
        if target.exists(): report[name]=json.loads(target.read_text())
    return report,failures
