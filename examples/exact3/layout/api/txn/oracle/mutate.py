"""Audit individual production files with kmutate and the committed K replay."""
import hashlib, loans, shutil
from test_reports import complete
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
    if len(keep)>100:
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
        fast=sys.argv[1:]==["--fast"]
        source=stages[0] if fast else stages[-1]
        test.write_text(loans.focused(replay,source,Path(d),out))
        # kmutate runs both commands in the same disposable copy.
        # A passing fast stage sometimes covered the entire closure.
        mark=here/".fast-pass"
        key=hashlib.sha256(test.read_bytes()).hexdigest()
        if not fast and mark.exists() and mark.read_text()==key:
            sys.exit(0)
        p=subprocess.Popen([os.environ["LASER"],"test",test,"--json"],
                           stdout=subprocess.PIPE,start_new_session=True)
        try:
            stdout,_=p.communicate(timeout=300)
        except subprocess.TimeoutExpired:
            os.killpg(p.pid,signal.SIGKILL)
            p.wait()
            (out/"timeout.txt").write_text(str(path))
            sys.exit(124)
        try:
            result=json.loads(stdout)
            entry,=result["entries"]
            assert Path(entry["path"]).resolve()==test.resolve()
            if entry["status"]=="rejected":
                # Retry a rejected subset with every reachable test.
                assert p.returncode and result["entry_errors"]
                if fast and len(stages)>1: sys.exit(0)
            else:
                complete(result,test)
                assert bool(p.returncode)==bool(result["failed"])
                if fast and result["ok"]: mark.write_text(key)
        except Exception:
            (out/"invalidated.txt").write_bytes(stdout)
            raise
        sys.stdout.buffer.write(stdout)
        sys.exit(p.returncode)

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
files=Path("SOURCES").read_text().split()+list(map(str,loans.paths()))
def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def stamp(record):
    return hashlib.sha256(json.dumps(record,sort_keys=True).encode()).hexdigest()

def inputs():
    # Hash the actual producer sources as well as the generated join.
    # In particular, exchange is generated from shared.lsrk and the
    # entry can change without a single byte changing inside txn/.
    api=here.parent
    paths=set((api/"shared").glob("*.lsrk")) | set((api/"core").glob("*.lsrk"))
    paths.update(api/p for p in ("shared.lsrk","projection.lsrk","boundary.lsrk","journal.lsrk",
        "tree/session.lsrk","tree/provider.lsrk","tree/pages.lsrk","tree/journal.lsrk",
        "jobs/oracle/adapter/exports.lsrk","oracle/imports.py","oracle/run.py",
        "vendor/layout/unit/lib.lsrk","tree/oracle/adapter/admission.lsrk"))
    for group in ("lengths","text","lists","tree","graph","scene","views","leaf","observe","jobs"):
        manifest=api/group/"SOURCES"
        paths.add(manifest)
        paths.update(manifest.parent/name for name in manifest.read_text().split())
    for manifest in (api/"jobs/CONSUMERS",here/"SOURCES",here/"live/SOURCES",here/"owners/SOURCES"):
        paths.add(manifest)
        paths.update(manifest.parent/name for name in manifest.read_text().split())
    paths.update(p for p in api.glob("**/vendor/base/**/*") if p.is_file() and p.name!="SNAPSHOT.md")
    paths.update(api/"lengths/oracle"/f for f in ("values.lsrk","probe.lsrk","replay.lsrk"))
    paths.update((here/"oracle").rglob("*.lsrk"))
    paths.update(here/f for f in ("live/SHARED","repro/live_session.lsrk","oracle/turns.txt",
        "oracle/roots.txt","oracle/products.txt","oracle/root_cases.py","oracle/products.py",
        "oracle/mutate.py","oracle/loans.py","oracle/test_reports.py","oracle/style.py"))
    return dict(compiler=os.environ.get("K_PIN") or os.environ["LASER_PIN"],
        sources={p.relative_to(api).as_posix():digest(p) for p in sorted(paths)},
        generated={name:digest(out/name) for name in ["audit.lsrk","exchange.lsrk"]},
        kmutate=digest(shutil.which("kmutate")))

def limit(file):
    return 40 if file in ("products.lsrk","common.lsrk","undo.lsrk","rollback.lsrk","publication.lsrk","control.lsrk") else 6

current=inputs()
key=stamp(current)
pin=current["compiler"]
records={}
def save():
    (out/"mutation-inputs.json").write_text(json.dumps(current,indent=2)+"\n")
    (out/"mutation-history.json").write_text(json.dumps(records,indent=2)+"\n")

def valid(file,entry):
    rows=entry["cases"]
    return (entry["compiler"]==pin and entry["inputs"]==key and
        entry["digest"]==stamp([key,file,rows]) and len(rows)==limit(file) and
        all(accepted(dict(r,file=file,line=str(r["line"]))) for r in rows))

if not sys.argv[1:]:
    for folder in (Path("oracle"),out):
        path=folder/"mutation-inputs.json"
        if not path.exists() or json.loads(path.read_text())!=current: continue
        for file,entry in json.loads((folder/"mutation-history.json").read_text()).items():
            if file in files and valid(file,entry):
                records[file]=entry
                report[file]=entry["cases"]
retained=dict(laser=pin,inputs_sha256=key,files=sorted(report))
(out/"retained.json").write_text(json.dumps(retained))
print("mutation inputs",key,"retained",len(report),"of",len(files),flush=True)
for file in sys.argv[1:] or [f for f in files if f not in report]:
    assert file in files,file
    os.environ["TXN_FILE"]=file
    path=out/(file+".tsv")
    path.parent.mkdir(exist_ok=True)
    path.unlink(missing_ok=True)
    process=subprocess.run(["kmutate",file,"--root",".","--jobs","2","--seed","1","--max",str(limit(file)),
        "--out",path,"--fast",cmd+" --fast","--run",cmd])
    if process.returncode not in (0,1): process.check_returncode()
    if not path.exists(): raise RuntimeError("Unchanged replay failed for "+file)
    rows=list(csv.DictReader(path.open(),delimiter="\t"))
    cases=[dict(line=int(r["line"]),was=r["was"],became=r["became"],result=r["result"]) for r in rows]
    for marker in ("invalidated.txt","timeout.txt","selection-error.txt"):
        assert not (out/marker).exists(),(file,marker)
    report[file]=cases
    records[file]=dict(compiler=pin,inputs=key,digest=stamp([key,file,cases]),cases=cases)
    ok=valid(file,records[file]) and ok
    save()
assert inputs()==current, "mutation inputs changed during sweep"
save()
(out/"mutation.json").write_text(json.dumps(report,indent=2))
sys.exit(0 if ok else 1)
