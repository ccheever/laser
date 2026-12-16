"""Validate a per-file sample before reusing it or scheduling kmutate."""
import csv, hashlib, json, os, shutil, subprocess, sys
from pathlib import Path
from mutant import focus, here, loans, out

os.environ["TXN_ORIGINAL"]=str(here)
os.environ["TMPDIR"]=str(out)
if sys.platform=="darwin":os.environ["CCC_OVERRIDE_OPTIONS"]="x-fuse-ld=lld"
cmd="python3 -B oracle/mutant.py"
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
    # The complete fixture input is recorded below. Only selected
    # test declarations reach the compiler in a focused replay.
    fixtures=set((here/"oracle").rglob("*.lsrk"))|set((here/"repro").glob("*.lsrk"))
    paths.update(here/f for f in ("live/SHARED","oracle/turns.txt",
        "oracle/roots.txt","oracle/products.txt","oracle/root_cases.py","oracle/products.py",
        "oracle/mutant.py","oracle/loans.py","oracle/test_reports.py","oracle/style.py"))
    return dict(compiler=os.environ.get("K_PIN") or os.environ["LASER_PIN"],
        sources={p.relative_to(api).as_posix():digest(p) for p in sorted(paths)},
        fixtures={p.relative_to(api).as_posix():digest(p) for p in sorted(fixtures)},
        replay=digest(out/"audit.lsrk"),exchange=digest(out/"exchange.lsrk"),
        kmutate=digest(shutil.which("kmutate")))

def limit(file):
    return 40 if file in ("products.lsrk","common.lsrk","undo.lsrk","rollback.lsrk","publication.lsrk","control.lsrk") else 6

def keys(current):
    # The focused replay includes the entire original reverse call graph
    # for the file, before any condition can be removed. Adding a case
    # invalidates each file it exercises, even through indirect calls.
    shared={k:v for k,v in current.items() if k not in ("fixtures","replay")}
    # Project local production files through the call graph too. All
    # peer modules and vendor inputs always participate in the key.
    shared["sources"]={name:value for name,value in current["sources"].items()
                       if not (name.startswith("txn/") and name[4:] in files)}
    replay=(out/"audit.lsrk").read_text()
    result={}
    for file in files:
        original=loans.transaction_body(Path(file).read_text())
        assert replay.count(original)==1,file
        stages=list(focus(replay,original,original))
        result[file]=stamp([shared,file,digest(file),stages])
    return result

current=inputs()
fingerprints=keys(current)
pin=current["compiler"]
records={}
def save():
    (out/"mutation-inputs.json").write_text(json.dumps(dict(current,fingerprints=fingerprints),indent=2)+"\n")
    (out/"mutation-history.json").write_text(json.dumps(records,indent=2)+"\n")

def valid(file,entry):
    rows=entry["cases"]
    key=fingerprints[file]
    return (entry["compiler"]==pin and entry["inputs"]==key and
        entry["digest"]==stamp([key,file,rows]) and len(rows)==limit(file) and
        all(accepted(dict(r,file=file,line=str(r["line"]))) for r in rows))

if not sys.argv[1:]:
    for folder in (Path("oracle"),out):
        path=folder/"mutation-inputs.json"
        if not path.exists(): continue
        previous=json.loads(path.read_text())
        if previous.get("compiler")!=pin or "fingerprints" not in previous: continue
        if previous["kmutate"]!=current["kmutate"] or previous["exchange"]!=current["exchange"]: continue
        if any(previous["sources"].get(k)!=v for k,v in current["sources"].items()
               if not (k.startswith("txn/") and k[4:] in files)): continue
        for file,entry in json.loads((folder/"mutation-history.json").read_text()).items():
            if file in files and previous["fingerprints"].get(file)==fingerprints[file] and valid(file,entry):
                records[file]=entry
                report[file]=entry["cases"]
retained=dict(laser=pin,inputs_sha256=stamp(current),files=sorted(report))
(out/"retained.json").write_text(json.dumps(retained))
print("mutation inputs",stamp(current),"retained",len(report),"of",len(files),flush=True)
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
    key=fingerprints[file]
    records[file]=dict(compiler=pin,inputs=key,digest=stamp([key,file,cases]),cases=cases)
    ok=valid(file,records[file]) and ok
    save()
assert inputs()==current, "mutation inputs changed during sweep"
save()
(out/"mutation.json").write_text(json.dumps(report,indent=2))
sys.exit(0 if ok else 1)
