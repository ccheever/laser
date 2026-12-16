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
    ("rows[45]=open.start","rows[45]=open.start+1","standalone_block"),
    ("if url==0: return n","if url==1: return n","stream_hash_"),
    ("if mode!=2 or (flags&4)!=0:", "if mode==2 or (flags&4)!=0:", "stream_header_"),
    ("if q[5]==1: return -6","if q[5]==1: return -7","stream_html_"),
    ("if first!=0 and not web_chunks_put", "if first==0 and not web_chunks_put","stream_error_"),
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

def driver_hash(selection):
    # The replay digest covers expanded K plus imports. Also cover the
    # scripts and raw vectors a mutant reads, including equivalent edits
    # that produce the same expanded test program.
    import inspect,sys
    h=hashlib.sha256()
    main=sys.modules["__main__"]
    for fn in (main.source,main.fixture,main.replay,main.test,complete,probe):
        h.update(inspect.getsource(fn).encode()+b"\0")
    paths=["check.sh","oracle/replay.py"]
    if selection=="chunk_stream":
        paths+=["oracle/stream.py","oracle/stream.lsrk","oracle/stream.txt"]
    elif selection=="chunk_api":
        paths+=["oracle/ratchets.txt","oracle/ratchets.lsrk"]
    elif selection in ("chunk_policy","chunk_documents"):
        paths+=["oracle/vectors.txt","oracle/policy.lsrk"]
    elif selection in ("chunk_semantic","chunk_diagnostic"):
        paths+=["oracle/semantic.txt","oracle/semantic.lsrk"]
    else:
        paths+=["oracle/closure.txt","oracle/closure.lsrk","oracle/ceiling.txt"]
    for path in paths:
        h.update(path.encode()+b"\0"+Path(path).read_bytes()+b"\0")
    return h.hexdigest()

def reusable(previous,pin,digest,driver):
    return (previous.get("compiler")==pin and previous.get("driver_sha256")==driver
            and previous.get("sha256")==sweep_hash(pin,digest))

def campaign(work,fingerprint):
    history=json.loads(Path("oracle/mutation-history.json").read_text())
    env=dict(os.environ,WEB_TYPES=str(Path(os.environ.get("WEB_TYPES","../types.lsrk")).resolve()))
    counts={}
    findings=[]
    for file in sorted(Path(".").glob("chunk_*.lsrk")):
        digest=fingerprint(file.stem)
        previous=history.get(file.name,{})
        driver=driver_hash(file.stem)
        if reusable(previous,env["K_PIN"],digest,driver):
            # A matching replay_on marker cannot legitimize another compiler.
            stale=dict(previous,compiler="previous",replay_on=env["K_PIN"])
            assert not reusable(stale,env["K_PIN"],digest,driver)
            counts[file.name]=dict(previous,retained=True)
            continue
        env["MUTATING_CHUNK"]=file.stem
        prefix='. "$CHUNKS_SHELL_ENV" && ' if env.get("CHUNKS_SHELL_ENV") else ""
        path=work/(file.stem+".tsv")
        path.unlink(missing_ok=True)
        run=sp.run(["kmutate",file,"--root",".","--jobs","2","--max","40",
                    "--fast",prefix+"./check.sh mutant","--run",prefix+"./check.sh mutant-all",
                    "--out",path],env=env)
        # kmutate returns 1 for every survivor, including equivalent changes.
        # Require a fresh, complete report and account for every row below.
        if run.returncode not in (0,1) or not path.is_file():
            raise RuntimeError(f"kmutate {file} failed ({run.returncode})")
        with path.open() as stream:
            rows=list(csv.DictReader(stream,delimiter="\t"))
        if not rows or run.returncode!=int(any(r["result"]!="refused" for r in rows)):
            raise RuntimeError(f"inconsistent kmutate output for {file}")
        counts[file.name]=dict(compiler=env["K_PIN"],driver_sha256=driver,sha256=sweep_hash(env["K_PIN"],digest),seeded=len(rows),refused=sum(row["result"]=="refused" for row in rows))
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
