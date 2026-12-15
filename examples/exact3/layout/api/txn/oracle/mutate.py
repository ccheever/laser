"""Audit individual production files with kmutate and the committed K replay."""
import csv, json, os, re, signal, subprocess, sys, tempfile
from pathlib import Path
here=Path.cwd()
out=Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"txn"
if os.environ.get("KMUTATE_ROOT"):
    out=Path(os.environ["TXN_AUDIT_OUT"])
else:
    os.environ["TXN_AUDIT_OUT"]=str(out)

def focus(replay,file):
    # Keep declarations verbatim. Select the test roots for the affected
    # behavior, plus one committed turn and one ordered-root vector.
    pattern=r"(?m)^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum) (\w+)"
    matches=list(re.finditer(pattern,replay))
    decl={m[1]:replay[m.start():(matches[i+1].start() if i+1<len(matches) else len(replay))]
          for i,m in enumerate(matches)}
    assert len(decl)==len(matches)
    def selected(name):
        if not name.startswith("test_la_txn_"): return False
        if "_private_fields" in name: return file=="fields.lsrk"
        if "_private_value" in name: return file=="incremental.lsrk"
        if "_restore_guard" in name: return file=="restore.lsrk"
        if "_control_" in name: return file=="control.lsrk"
        if "_review_" in name: return file=="publication.lsrk"
        if "_undo_" in name: return file=="undo.lsrk"
        if "_common_" in name: return file=="common.lsrk"
        if file=="common.lsrk": return False
        if "_product_" in name: return file=="products.lsrk"
        if "_retirement" in name: return file=="retirement.lsrk"
        if "_holds" in name: return file=="holds.lsrk"
        if "_snapshot" in name: return file=="snapshot.lsrk"
        if "_isolated" in name or "_frame_policy" in name or "_borrowed_answer" in name: return file=="isolated.lsrk"
        if "_validate_retry" in name: return file=="validate.lsrk"
        if "_turn_" in name: return name.endswith("_8") or file=="rollback.lsrk"
        if "_roots_" in name: return name.endswith("_4") or file in ("revalidate.lsrk","validate.lsrk")
        if name in ("test_la_txn_move","test_la_txn_reuse","test_la_txn_commit"):
            return file in ("rollback.lsrk","incremental.lsrk","fields.lsrk","restore.lsrk")
        return True
    queue=[k for k in decl if selected(k)]
    seen=set(queue)
    while queue:
        for word in re.findall(r"\w+",decl[queue.pop()]):
            if word in decl and word not in seen:
                seen.add(word)
                queue.append(word)
    return "\n".join(v for k,v in decl.items() if k in seen)

if os.environ.get("KMUTATE_ROOT"):
    with tempfile.TemporaryDirectory(dir=out) as d:
        test=Path(d)/"fault.lsrk"
        original=Path(os.environ["TXN_ORIGINAL"])
        path=Path(os.environ["TXN_FILE"])
        replay=(out/"audit.lsrk").read_text()
        before=(original/path).read_text()
        assert replay.count(before)==1,path
        test.write_text(focus(replay.replace(before,path.read_text()),str(path)))
        p=subprocess.Popen([os.environ["LASER"],"test",test,"--json"],start_new_session=True)
        try: sys.exit(p.wait(timeout=120))
        except subprocess.TimeoutExpired:
            os.killpg(p.pid,signal.SIGKILL)
            p.wait()
            (out/"timeout.txt").write_text(str(path))
            sys.exit(124)

os.environ["TXN_ORIGINAL"]=str(here)
os.environ["TMPDIR"]=str(out)
if sys.platform=="darwin":os.environ["CCC_OVERRIDE_OPTIONS"]="x-fuse-ld=lld"
cmd="python3 -B oracle/mutate.py"
exceptions=list(csv.DictReader(Path("mutation-survivors.tsv").open(),delimiter="\t"))
def accepted(row):
    if row["result"]=="refused": return True
    return row["result"]=="SURVIVED" and any(all(row[k]==entry[k] for k in ["file","line","was","became"]) for entry in exceptions)
(out/"timeout.txt").unlink(missing_ok=True)
report={}
ok=True
files=Path("SOURCES").read_text().split()
for file in sys.argv[1:] or sorted(files,key=lambda f:f not in ("snapshot.lsrk","products.lsrk")):
    os.environ["TXN_FILE"]=file
    path=out/(file+".tsv")
    path.unlink(missing_ok=True)
    limit=40 if file in ("products.lsrk","common.lsrk","undo.lsrk","rollback.lsrk","publication.lsrk") else 6
    process=subprocess.run(["kmutate",file,"--root",".","--jobs","2","--seed","1","--max",str(limit),
        "--out",path,"--run",cmd])
    if process.returncode not in (0,1): process.check_returncode()
    if not path.exists(): raise RuntimeError("Unchanged replay failed for "+file)
    rows=list(csv.DictReader(path.open(),delimiter="\t"))
    report[file]=[dict(line=int(r["line"]),was=r["was"],became=r["became"],result=r["result"]) for r in rows]
    ok=ok and len(rows)==limit and all(accepted(row) for row in rows)
(out/"mutation.json").write_text(json.dumps(report,indent=2))
assert not (out/"timeout.txt").exists(), "nonterminating mutation"
sys.exit(0 if ok else 1)
