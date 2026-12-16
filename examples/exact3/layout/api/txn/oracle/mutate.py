"""Audit individual production files with kmutate and the committed K replay."""
import hashlib, loans
import csv, json, os, re, signal, subprocess, sys, tempfile
from pathlib import Path
here=Path.cwd()
out=Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"txn"
if os.environ.get("KMUTATE_ROOT"):
    out=Path(os.environ["TXN_AUDIT_OUT"])
else:
    os.environ["TXN_AUDIT_OUT"]=str(out)

def focus(replay,before,after):
    # Build the reverse call graph before mutation. Keep EVERY test that
    # can reach the altered declaration, then close over its dependencies.
    # A mutated guard can remove a call, so selecting from the mutant
    # alone would be unsound. Unchanged copies run all users of the file.
    pattern=r"(?m)^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum) (\w+)"
    matches=list(re.finditer(pattern,replay))
    decl={m[1]:replay[m.start():(matches[i+1].start() if i+1<len(matches) else len(replay))]
          for i,m in enumerate(matches)}
    assert len(decl)==len(matches)
    changed=set(re.findall(pattern,before))
    if before!=after:
        difference=next(i for i,(x,y) in enumerate(zip(before,after)) if x!=y)
        changed={list(re.finditer(pattern,before[:difference]))[-1][1]}
    users={}
    refs={}
    for name,body in decl.items():
        refs[name]=set(re.findall(r"\w+",re.sub(r"//[^\n]*","",body))) & decl.keys()
        for word in refs[name]: users.setdefault(word,set()).add(name)
    def closure(seed,edges):
        todo=list(seed)
        seen=set(todo)
        while todo:
            for word in edges.get(todo.pop(),()):
                if word not in seen:
                    seen.add(word)
                    todo.append(word)
        return seen
    tests=[k for k in closure(changed,users) if k.startswith("test_la_txn_")]
    assert tests,changed
    keep=closure(tests,refs)
    mutant=replay.replace(before,after)
    starts=list(re.finditer(pattern,mutant))
    assert [m[1] for m in starts]==list(decl)
    def emit(names):
        return "\n".join(mutant[m.start():(starts[i+1].start() if i+1<len(starts) else len(mutant))]
                         for i,m in enumerate(starts) if m[1] in names)
    # Try the small direct fixtures first. A survivor still has to pass
    # the full reachable set, including generated turn and root vectors.
    if before!=after and len(keep)>100:
        direct=[k for k in tests if refs[k]&changed]
        small=[k for k in direct if len(closure([k],refs))<100]
        if small:
            yield emit(closure(small,refs))
    yield emit(keep)

if os.environ.get("KMUTATE_ROOT"):
    with tempfile.TemporaryDirectory(dir=out) as d:
        test=Path(d)/"fault.lsrk"
        original=Path(os.environ["TXN_ORIGINAL"])
        path=Path(os.environ["TXN_FILE"])
        replay=(out/"audit.lsrk").read_text()
        before=loans.transaction_body((original/path).read_text())
        assert replay.count(before)==1,path
        try:
            stages=list(focus(replay,before,loans.transaction_body(path.read_text())))
        except Exception:
            (out/"selection-error.txt").write_text(str(path))
            raise
        for i,source in enumerate(stages):
            test.write_text(loans.focused(replay,source,Path(d),original.parent/"shared"))
            p=subprocess.Popen([os.environ["LASER"],"test",test,"--json"],
                               stdout=subprocess.PIPE,start_new_session=True)
            try:
                stdout,_=p.communicate(timeout=120)
            except subprocess.TimeoutExpired:
                os.killpg(p.pid,signal.SIGKILL)
                p.wait()
                (out/"timeout.txt").write_text(str(path))
                sys.exit(124)
            # A broken native invocation is never a killed mutant.
            try:
                result=json.loads(stdout)
                entry,=result["entries"]
                assert Path(entry["path"]).resolve()==test.resolve()
                assert entry["status"] in ("complete","rejected")
                if not p.returncode:
                    assert result["ok"] and entry["status"]=="complete" and result["passed"]>0
            except Exception:
                (out/"invalidated.txt").write_bytes(stdout)
                raise
            if i+1==len(stages):
                sys.stdout.buffer.write(stdout)
                sys.exit(p.returncode)
            # Compile errors in a smaller join are not test failures.
            if p.returncode and stdout.startswith(b'{"ok":false,"passed"') and json.loads(stdout)["failed"]:
                sys.exit(1)

os.environ["TXN_ORIGINAL"]=str(here)
os.environ["TMPDIR"]=str(out)
if sys.platform=="darwin":os.environ["CCC_OVERRIDE_OPTIONS"]="x-fuse-ld=lld"
cmd="python3 -B oracle/mutate.py"
exceptions=list(csv.DictReader(Path("mutation-survivors.tsv").open(),delimiter="\t"))
def accepted(row):
    if row["result"]=="refused": return True
    return row["result"]=="SURVIVED" and any(all(row[k]==entry[k] for k in ["file","line","was","became"]) for entry in exceptions)
(out/"timeout.txt").unlink(missing_ok=True)
(out/"invalidated.txt").unlink(missing_ok=True)
(out/"selection-error.txt").unlink(missing_ok=True)
report={}
ok=True
files=Path("SOURCES").read_text().split()
history=json.loads(Path("oracle/mutation-history.json").read_text())
def digest(f): return hashlib.sha256(Path(f).read_bytes()).hexdigest()
prior=json.loads(Path("oracle/owner-history.json").read_text())
# These are historical measurements. The old files retain their
# original compiler and base provenance even after a toolchain update.
# Invalidate reuse after any further input or vendored byte change.
def stamp(record):
    return hashlib.sha256(json.dumps(record,sort_keys=True).encode()).hexdigest()
vendor={p:digest(Path("..")/p) for p in prior["vendor_at_sweep"]}
pins=json.loads(Path("oracle/mutation-inputs.json").read_text())
eligible=(not sys.argv[1:] and vendor==prior["vendor_at_sweep"] and
          pins["compiler"]==os.environ.get("K_PIN",os.environ.get("LASER_PIN")) and
          pins["history"]==stamp(history) and pins["current"]==stamp(prior))
if eligible and all(digest(f)==v for f,v in history["tests"].items()):
    report={f:history["cases"][f] for f in files if digest(f)==history["source"].get(f)}
retained=dict(laser=history["laser"],files=sorted(report),history_sha256=stamp(history))
saved=[]
if eligible:
    for file,inputs in prior["inputs"].items():
        if all(digest(f)==v for f,v in inputs.items()):
            report[file]=prior["cases"][file]
            saved.append(file)
retained["current"]=dict(laser=prior["laser"],files=saved,history_sha256=stamp(prior))
assert all(accepted(dict(row,file=f,line=str(row["line"]))) for f,rows in report.items() for row in rows)
(out/"retained.json").write_text(json.dumps(retained))
for file in sys.argv[1:] or [f for f in files+list(map(str,loans.paths())) if f not in report]:
    os.environ["TXN_FILE"]=file
    path=out/(file+".tsv")
    path.parent.mkdir(exist_ok=True)
    path.unlink(missing_ok=True)
    limit=40 if file in ("products.lsrk","common.lsrk","undo.lsrk","rollback.lsrk","publication.lsrk","control.lsrk") else 6
    process=subprocess.run(["kmutate",file,"--root",".","--jobs","2","--seed","1","--max",str(limit),
        "--out",path,"--run",cmd])
    if process.returncode not in (0,1): process.check_returncode()
    if not path.exists(): raise RuntimeError("Unchanged replay failed for "+file)
    rows=list(csv.DictReader(path.open(),delimiter="\t"))
    report[file]=[dict(line=int(r["line"]),was=r["was"],became=r["became"],result=r["result"]) for r in rows]
    ok=ok and len(rows)==limit and all(accepted(row) for row in rows)
(out/"mutation.json").write_text(json.dumps(report,indent=2))
assert not (out/"invalidated.txt").exists(), "invalidated mutant trial"
assert not (out/"timeout.txt").exists(), "nonterminating mutation"
assert not (out/"selection-error.txt").exists(), "test selection failed"
sys.exit(0 if ok else 1)
