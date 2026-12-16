"""A fast replay gate plus the slower per-site campaign."""
import csv
import hashlib
import json
import os
from pathlib import Path
import subprocess as sp

# Disjoint observable errors are injected together. Require a failing
# comparison for each affected entry on the same committed inputs.
SEEDS=[
    ('b"A chunk does not parse as a module: ', 'b"A chunk fails to parse as a module: ',"resolve_0_"),
    ("row[5]>=2: name.live=1","row[5]>=2: name.live=0","resolve_1_"),
    ("helpers and kind==6","helpers and kind==5","resolve_2_"),
    ("span.bytes>=WEB_HOIST_THRESHOLD_BYTES", "span.bytes>WEB_HOIST_THRESHOLD_BYTES", "ratio_1"),
    ("limit>denom:", "limit>=denom:", "ratio_"),
    ("if b==43: b=45","if b==43: b=44","url_"),
    ("b==42 or b==59","b==41 or b==59","connect_"),
    ("value<=65535","value<65535","v2_"),
    ("b\"; worker-src 'none'\"","b\"; worker-src 'self'\"","base_"),
    ('b"importmap"','b"importmax"',"scan_"),
    ('b"An element is not closed"','b"An element is open"',"docs_"),
    ("prev==4: name.live=1","prev==4: name.live=0","session_"),
    ('b"get "','b"set "',"close_"),
    ("if prev==46: continue","if prev==47: continue","helpers_"),
]

def complete(file,stdout):
    data=json.loads(stdout)
    assert data["test_report_version"]==2 and data["entry_errors"]==0
    entry,=data.pop("entries")
    assert Path(entry["path"]).resolve()==file.resolve() and entry["status"]=="complete"
    tests=entry["tests"]
    assert tests and all(t["status"] in ("passed","failed") for t in tests)
    assert sum(t["status"]=="passed" for t in tests)==data["passed"]
    assert len(tests)==data["passed"]+data["failed"]
    data["complete_entries"]=[file.name]
    return data

def refuse(d,laser):
    src=(d/"replay.lsrk").read_text()
    for before,after,_ in SEEDS:
        assert before in src, before
        src=src.replace(before,after,1)
    f=d/"seeded.lsrk"
    f.write_text(src)
    p=sp.run([laser,"test",f,"--json"],stdout=sp.PIPE,text=True)
    data=complete(f,p.stdout)
    assert p.returncode==1 and not data["ok"] and not data["fuel_exhausted"]
    names=[f["test"] for f in data["failures"]]
    for _,_,prefix in SEEDS:
        assert any(n.startswith("test_web_chunks_"+prefix) for n in names),prefix
    return dict(command="laser test seeded.lsrk --json",changed=len(SEEDS),failed_checks=data["failed"])

def sweep_hash(compiler,digest):
    return hashlib.sha256(compiler.encode()+b"\0"+bytes.fromhex(digest)).hexdigest()

def campaign(work,fingerprint):
    history=json.loads(Path("oracle/mutation-history.json").read_text())
    env=dict(os.environ,WEB_TYPES=str(Path("../types.lsrk").resolve()))
    counts={}
    findings=[]
    for file in sorted(Path(".").glob("chunk_*.lsrk")):
        digest=fingerprint(file.stem)
        previous=history.get(file.name,{})
        if (previous and previous["replay_on"]==env["K_PIN"]
                and previous["sha256"]==sweep_hash(previous["compiler"],digest)):
            counts[file.name]=dict(previous,retained=True)
            continue
        env["MUTATING_CHUNK"]=file.stem
        command="./check.sh mutant"
        if env.get("CHUNKS_SHELL_ENV"):
            command='. "$CHUNKS_SHELL_ENV" && '+command
        path=work/(file.stem+".tsv")
        limit=80 if file.stem=="chunk_api" else 40
        path.unlink(missing_ok=True)
        run=sp.run(["kmutate",file,"--root",".","--jobs","1","--max",str(limit),"--run",command,"--out",path],env=env)
        # kmutate returns 1 for every survivor, including equivalent changes.
        # Require a fresh, complete report and account for every row below.
        if run.returncode not in (0,1) or not path.is_file():
            raise RuntimeError(f"kmutate {file} failed ({run.returncode})")
        with path.open() as stream:
            rows=list(csv.DictReader(stream,delimiter="\t"))
        if not rows or run.returncode!=int(any(r["result"]!="refused" for r in rows)):
            raise RuntimeError(f"inconsistent kmutate output for {file}")
        counts[file.name]=dict(compiler=env["K_PIN"],sha256=sweep_hash(env["K_PIN"],digest),seeded=len(rows),refused=sum(row["result"]=="refused" for row in rows))
        for row in rows:
            if row["result"]=="refused": continue
            key=f"{row['file']}\t{row['line']}\t{row['was']} to {row['became']}\t"
            if row["result"]!="SURVIVED" or key not in Path("mutation-survivors.tsv").read_text():
                findings.append(row)
    return dict(command="./check.sh mutate",files=counts,findings=findings)

def probe(d, laser, fixture):
    """Run the same Rust-derived replay cases in every individual mutant."""
    import re
    src = fixture.read_text()
    tests = re.findall(r"^pub fn (test_web_\w+)\(\) -> bool:",src,re.M)
    assert tests and len(tests)==src.count("pub fn test_web_")
    fixture.write_text(src.replace("pub fn test_web_", "@export_abi\npub fn test_web_"))
    lib=d/"libreplay.a"
    sp.run([laser,"build",fixture,"--dev","--lean","--force-all-checks",
            "--static-lib",lib,"--emit-abi",d/"abi"],check=True,stdout=sp.DEVNULL)
    calls=['#include "abi/replay.h"', 'int main(void) { bool ok;']
    for name in tests:
        calls.append(f'  ok=false; if (laser_{name}(&ok)!=0 || !ok) return 1;')
    calls.append('  return 0; }')
    (d/"run.c").write_text("\n".join(calls)+"\n")
    sp.run(["cc","-std=c11",d/"run.c",lib,"-lm","-o",d/"run"],check=True)
    sp.run([d/"run"],timeout=10,check=True)
    return dict(passed=len(tests))
