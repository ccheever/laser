"""Review the actual mechanical edits and repeat the same sample on demand."""
import csv
import hashlib
import json
from collections import Counter
import os
from pathlib import Path
import shutil
import subprocess
from tempfile import TemporaryDirectory


def rows(path):
    with path.open() as fp:
        return list(csv.DictReader(fp,delimiter="\t",quoting=csv.QUOTE_NONE))


def key(row):
    return tuple(row[k] for k in ("file","line","was","became"))


def identity(c, group):
    # Hash the actual build, including modules copied into the join,
    # and all potential private and vendored inputs to replay.
    root = c.ROOT
    folder = root/group
    paths = {folder/"check.sh", root/"types.lsrk", folder/"join.txt",
             folder/"oracle/vectors.txt", folder/"oracle/wasm-mutations"}
    for sub in (root/"vendor", root/"shared", folder):
        paths.update(sub.rglob("*.lsrk"))
    for name in ("group.py","group.js","group.lsrk","check.py","combined.py"):
        paths.add(root/"oracle"/name)
    paths.update((root/"shared/oracle").glob("*.py"))
    paths.update((folder/"oracle").glob("*.py"))
    inputs = {str(p.relative_to(root)): hashlib.sha256(p.read_bytes()).hexdigest()
              for p in sorted(paths) if p.is_file()}
    inputs["K_PIN"] = os.environ["K_PIN"]
    inputs["EXACT3_PIN"] = os.environ["EXACT3_PIN"]
    inputs["joined"] = hashlib.sha256((c.WORK/"hybrid.lsrk").read_bytes()).hexdigest()
    return hashlib.sha256(json.dumps(inputs, sort_keys=True).encode()).hexdigest()


def verified(c, group):
    directory = c.ROOT/group/"oracle/current"
    if not directory.exists():
        return {}
    stamp = json.loads((directory/"inputs.json").read_text())
    assert stamp["compiler"] == os.environ["K_PIN"] and stamp["sha256"] == identity(c, group), group
    reasons = rows(directory/"equivalent.tsv") if (directory/"equivalent.tsv").exists() else []
    assert all(r["reason"].strip() for r in reasons)
    seen = Counter()
    summary = {}
    for file in sorted((c.ROOT/group).glob("*.lsrk")):
        path = directory/(file.stem+".tsv")
        assert hashlib.sha256(path.read_bytes()).hexdigest() == stamp["outputs"][path.name]
        tests = rows(path)
        assert 0 < len(tests) <= 40
        lines = file.read_text().splitlines()
        for row in tests:
            assert row["file"] == str(file.relative_to(c.ROOT))
            assert row["source"] == lines[int(row["line"])-1].strip()
            assert row["result"] in ("refused","SURVIVED")
            if row["result"] == "SURVIVED":
                seen[key(row)] += 1
        summary[file.name] = dict(tried=len(tests), refused=sum(t["result"]=="refused" for t in tests))
    assert seen == Counter(map(key,reasons)), seen
    return dict(inputs=stamp, results=summary)


def audit(c, group, fresh):
    folder=c.ROOT/group
    reasons=folder/"mutation-survivors.tsv"
    known=rows(reasons) if reasons.exists() else []
    assert all(r["reason"].strip() for r in known)
    found=Counter()
    report={}
    for file in sorted(folder.glob("*.lsrk")):
        path=folder/"oracle"/(file.stem+".tsv")
        rel=str(file.relative_to(c.ROOT))
        trials=rows(path)
        if fresh:
            with TemporaryDirectory(dir=c.WORK) as d:
                for dep in ("vendor","oracle","shared",group):
                    shutil.copytree(c.ROOT/dep, Path(d)/dep)
                for item in ("GROUPS.tsv","types.lsrk"):
                    shutil.copyfile(c.ROOT/item,Path(d)/item)
                test='ulimit -t 25 && CARGO_TARGET_DIR="$KMUTATE_ROOT/target" ./'+group+'/check.sh replay'
                if (folder/"oracle/wasm-mutations").exists():
                    test=test.removesuffix("replay")+"mutant"
                    if group=="media":
                        test+=" "+file.stem
                dst=c.WORK/path.name
                cmd=["kmutate",rel,"--root",".","--run",test,"--jobs","2",
                     "--max",str(min(40,len(trials))),"--out",str(dst)]
                ret=subprocess.run(cmd,cwd=d).returncode
                records=rows(dst)
                assert len(records)==min(40,len(trials))
                assert ret==int(any(t["result"]=="SURVIVED" for t in records))
                trials=records
        assert trials
        lines=file.read_text().splitlines()
        refused=0
        for row in trials:
            assert row["file"]==rel and lines[int(row["line"])-1].strip()==row["source"]
            if row["result"]=="refused":
                refused+=1
            elif row["result"]=="SURVIVED":
                found[key(row)]+=1
            else:
                raise RuntimeError(row)
        report[rel]=dict(tried=len(trials),refused=refused,equivalent=len(trials)-refused)
    expected = Counter(map(key,known))
    if fresh:
        assert not (found-expected), found-expected
    else:
        assert found==expected,found
    return dict(current=verified(c,group), historical=not fresh, results=report,reproduce="./check.sh audit",fresh=fresh)


def directed(c, src, changes):
    refused=[]
    for i,(before,after) in enumerate(changes):
        assert src.count(before)==1, before
        (c.WORK/"fault.lsrk").write_text(src.replace(before,after))
        cmd=[c.LASER,"test","fault.lsrk","--pilot-fuel","200000000"]
        result=subprocess.run(cmd,cwd=c.WORK,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (c.WORK/f"fault_{i}.log").write_text(result.stdout)
        if result.returncode==0 or "FAIL test_ah_" not in result.stdout:
            raise RuntimeError(f"unconfirmed {before} -> {after}: {result.stdout[:300]}")
        refused.append([before,after])
        print("refused",before,flush=True)
    c.LOG.append("$LASER test fault.lsrk --pilot-fuel 200000000 for each directed edit")
    return refused
