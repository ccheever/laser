"""Replay each non-equivalent survivor against its new test, without Rust."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from join import join, replay, focused

def rows(file):
    with open(file, newline="") as stream:
        yield from csv.DictReader(stream, delimiter="\t", quoting=csv.QUOTE_NONE)

def key(row):
    return row["file"], int(row["line"]), row["was"], row["became"]

def test(source, case, reject):
    with tempfile.TemporaryDirectory() as directory:
        path=Path(directory)/"sample.lsrk"
        path.write_text(focused(source,case=case))
        p=subprocess.run([os.environ["LASER"],"test",path,"--json"],
                         capture_output=True,text=True,timeout=60)
        result=json.loads(p.stdout)
        assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
        assert bool(p.returncode)==reject and result["failed"]==int(reject), (case,result)
        assert result["passed"]==int(not reject)

def variants(row):
    file,line,old,new=key(row)
    original=Path(file).read_text()
    lines=original.splitlines(keepends=True)
    target=lines[line-1]
    assert target.strip()==row["source"]
    # kmutate reports a line but no column. Exercise each possible token.
    pattern=re.escape(old)
    if old in ("<",">"):
        pattern=r"(?<![<>-])"+pattern+r"(?![<>=])"
    if old.isalpha():
        pattern=r"\b"+pattern+r"\b"
    for hit in re.finditer(pattern,target):
        lines[line-1]=target[:hit.start()]+new+target[hit.end():]
        yield file,line,hit.start(),original,"".join(lines)

def check(item):
    file,line,column,original,changed=item
    assert source.count(original)==1
    test(source.replace(original,changed,1),"mut_"+Path(file).stem,True)
    return file,line,column

source=replay(join())
samples=list(rows("mutation-samples.tsv"))
reaudit=list(rows("mutation-reaudit.tsv"))
reasons=list(rows("mutation-survivors.tsv"))
assert all(r["reason"].strip() for r in reasons)
equivalent={key(r) for r in reasons}
survivors=[r for r in samples+reaudit if r["result"]=="SURVIVED"]
assert equivalent <= {key(r) for r in survivors}
for campaign in (samples, reaudit):
    assert Counter(r["file"] for r in campaign)=={f:40 for f in Path("order").read_text().split()}
    for r in campaign:
        assert Path(r["file"]).read_text().splitlines()[int(r["line"])-1].strip()==r["source"]
cases={}
changed=0
for row in survivors:
    if key(row) in equivalent:
        continue
    changes=list(variants(row))
    assert changes, row
    changed+=1
    for item in changes:
        cases[item[:3]+(row["became"],)]=item

print(Counter(r["result"] for r in samples),flush=True)
with ThreadPoolExecutor(max_workers=2) as pool:
    for file in sorted({item[0] for item in cases.values()}):
        test(source,"mut_"+Path(file).stem,False)
    for fault in pool.map(check,cases.values()):
        print("rejected",*fault,flush=True)
print(json.dumps(dict(
    sample_sha256=hashlib.sha256(Path("mutation-samples.tsv").read_bytes()).hexdigest(),
    reasons_sha256=hashlib.sha256(Path("mutation-survivors.tsv").read_bytes()).hexdigest(),
    reaudit_sha256=hashlib.sha256(Path("mutation-reaudit.tsv").read_bytes()).hexdigest(),
    reaudit=Counter(r["result"] for r in reaudit),
    original=Counter(r["result"] for r in samples),
    files=len(set(r["file"] for r in samples)),
    equivalent=len(equivalent), newly_rejected=changed, token_replays=len(cases))))
