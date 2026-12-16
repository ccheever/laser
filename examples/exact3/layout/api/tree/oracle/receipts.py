"""Record actual kmutate copies and verify reusable stages without running a sweep."""
import csv
import json
import os
import sys
from pathlib import Path
import run_tree as tree
from sweep import focus, inputs, selected, sha, suite

ledger=Path("oracle/audit.tsv")
manifest=Path("oracle/audit-inputs.json")
columns="file line class was became result stage compiler inputs_sha256 mutant_sha256 replay_sha256 replacement".split()

def rows(path):
    with path.open() as stream:
        return list(csv.DictReader(stream,delimiter="\t",quoting=csv.QUOTE_NONE))

def stamp(obj):
    return sha(json.dumps(obj,sort_keys=True,separators=(",",":")).encode())

def collect(folder,names):
    # Run in the source checkout used by kmutate, before adding any tests.
    os.environ["KMUTATE_ROOT"]=str(Path.cwd())
    src=suite()
    baseline=inputs(src)
    records=[]
    manifests={}
    for name in names:
        source=Path(name).read_bytes()
        original=sha(source)
        lines=source.decode().splitlines(keepends=True)
        runs=folder/(name+".runs")
        def result(key,stage):
            return json.loads((runs/(key+"."+stage)).read_text())
        def passed(key,stage):
            return (runs/(key+"."+stage+".ok")).exists()
        fast=result(original,"fast")
        assert passed(original,"fast") and passed(original,"full")
        assert result(original,"full")["body"]==baseline["joined"]
        assert sha(selected(src,name).encode())==fast["body"]
        info=dict(files=baseline,fast=fast["body"],compiler_binary=fast["compiler"],
                  seed=5,max_faults=40,jobs=2,driver="oracle/audit.sh "+name)
        stamp_id=stamp(info)
        manifests[stamp_id]=info
        changes={}
        for path in runs.glob("*.fast"):
            key=path.stem
            if key==original: continue
            data=(runs/key).read_bytes()
            assert sha(data)==key
            altered=data.decode().splitlines(keepends=True)
            assert len(altered)==len(lines)
            i,=[i for i,(a,b) in enumerate(zip(lines,altered)) if a!=b]
            changes[key]=(i+1,altered[i].rstrip("\n"))
        for row in rows(folder/(name+".tsv")):
            assert row["file"]==name and row["result"] in ("refused","SURVIVED"),row
            line=int(row["line"])
            old=lines[line-1].rstrip("\n")
            was,now=row["was"],row["became"]
            if now=="(removed)": was+=" "; now=""
            possible={old[:i]+now+old[i+len(was):] for i in range(len(old)) if old.startswith(was,i)}
            matches=[k for k,(n,s) in changes.items() if n==line and s in possible]
            assert matches,row
            key=matches[0]
            replacement=changes.pop(key)[1]
            stage="full" if passed(key,"fast") else "fast"
            log=result(key,stage)
            assert log["pin"]==baseline["compiler"] and log["compiler"]==fast["compiler"]
            assert passed(key,stage)==(row["result"]=="SURVIVED")
            records.append([row[c] for c in columns[:6]]+
                [stage,log["pin"],stamp_id,key,log["body"],json.dumps(replacement)])
        assert not changes,changes
    (folder/"receipt.json").write_text(json.dumps([records,manifests],indent=2)+"\n")

def combine(files):
    records=[]
    manifests={}
    for file in files:
        entries,info=json.loads(Path(file).read_text())
        records+=entries
        manifests.update(info)
    manifest.write_text(json.dumps(manifests,sort_keys=True,indent=2)+"\n")
    with ledger.open("w") as stream:
        print(*columns,sep="\t",file=stream)
        for record in records:
            assert all("\t" not in p for p in record)
            print(*record,sep="\t",file=stream)

def mutant(row):
    name=row["file"]
    lines=Path(name).read_text().splitlines(keepends=True)
    lines[int(row["line"])-1]=json.loads(row["replacement"])+"\n"
    body="".join(lines)
    assert sha(body.encode())==row["mutant_sha256"]
    return body

def selection(src,name):
    # For files discovered through the fallback, check the exact same
    # program hash without rebuilding a dependency graph per test.
    if name=="windows.lsrk": return focus(src,["frame_limits","anonymous_fields"])
    return selected(src,name)

def verify():
    os.environ["KMUTATE_ROOT"]=str(Path.cwd())
    src=suite()
    current=inputs(src)
    known=json.loads(manifest.read_text())
    reasons={(r["file"],r["line"],r["was"],r["became"]) for r in rows(Path("mutation-survivors.tsv"))}
    stages={}
    counted={}
    rechecks=[]
    clean=set()
    records=rows(ledger)
    for row in records:
        name=row["file"]
        identity=row["inputs_sha256"]
        info=known[identity]
        if identity not in stages:
            assert stamp(info)==identity
            old=info["files"]
            # The fast program contains only the transitive K declarations
            # used by this file's tests. New, unrelated cases can change
            # the full program without changing that executable input.
            required=[p for p in old if p not in ("joined","tree/SOURCES") and
                      not (p.startswith("tree/oracle/") and p.endswith(".lsrk") and "/adapter/" not in p)]
            matches=all(old[p]==current.get(p) for p in required)
            stages[identity]={"full":old==current,"fast":matches and info["fast"]==sha(selection(src,name).encode())}
        assert row["compiler"]==info["files"]["compiler"]
        assert current["tree/"+name]==info["files"]["tree/"+name],name
        body=mutant(row)
        changed=src.replace(Path(name).read_text(),body)
        assert changed!=src
        if stages[identity][row["stage"]]:
            actual=selection(changed,name) if row["stage"]=="fast" else changed
            assert sha(actual.encode())==row["replay_sha256"],row
        key=(name,row["line"],row["was"],row["became"])
        if key in FOLLOWUP:
            test=FOLLOWUP[key]
            for fail,program in enumerate((src,changed)):
                if not fail and test in clean: continue
                clean.add(test)
                path=f"confirm_{len(rechecks)}_{fail}.lsrk"
                (tree.out/path).write_text(focus(program,[test]))
                reply=tree.test_entry(path,fail=bool(fail))
                assert reply["passed"]+reply["failed"]==1
            rechecks.append(key)
        elif row["result"]=="SURVIVED":
            assert key in reasons,key
        else:
            assert row["result"]=="refused"
            if stages[identity][row["stage"]]:
                counted[name]=counted.get(name,0)+1
    assert len(rechecks)==len(FOLLOWUP)
    print("Sweep records",len(records),"current refusals",counted,"direct confirmations",len(rechecks),flush=True)
    return dict(records=len(records),refused=counted,confirmed=rechecks,
                inputs_sha256=sha(manifest.read_bytes()),ledger_sha256=sha(ledger.read_bytes()))

# Require clean success and an actual failed test on each surviving defect.
# Stalled ordering traces also need an isolated, completed test failure.
FOLLOWUP={
    ("windows.lsrk","21","walk[1]==0","false"):"frame_spare",
    ("windows.lsrk","28","walk[1]==2","true"):"frame_spare",
    ("bitmap.lsrk","30","false","true"):"extend_credits",
    ("bitmap.lsrk","101","<","<="):"removal_tail",
    ("bitmap.lsrk","117","b.up and as_u64(i)>=size and la_tree_has(m:, h:, r:, i: as_u32(size-1))","true"):"rotate_span",
    ("order.lsrk","40","not la_simple_tree_contains(m:, key: child)","false"):"order_capacity",
    ("order.lsrk","90","false","true"):"order_capacity",
    ("order.lsrk","95","false","true"):"order_capacity",
    ("order.lsrk","262","false","true"):"order_capacity",
    ("order.lsrk","53","<","<="):"number_end",
    ("order.lsrk","131","g.count!=0","false"):"append_detach",
    ("order.lsrk","175","j<n-1","false"):"append_detach",
    ("tree.lsrk","156","nan!=0","true"):"check_lengths_request",
    ("order.lsrk","209","j!=to","false"):"move_limit",
    ("order.lsrk","225","i<to","false"):"move_limit",
}

if __name__=="__main__":
    if sys.argv[1]=="collect": collect(Path(sys.argv[2]),sys.argv[3:])
    elif sys.argv[1]=="combine": combine(sys.argv[2:])
    else: raise SystemExit("use collect DIRECTORY FILE... or combine RECEIPT...")
