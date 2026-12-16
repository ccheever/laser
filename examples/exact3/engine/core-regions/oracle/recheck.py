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
from verdict import complete, OPTIONS

def rows(file):
    with open(file, newline="") as stream:
        yield from csv.DictReader(stream, delimiter="\t", quoting=csv.QUOTE_NONE)

def key(row):
    return row["file"], int(row["line"]), row["was"], row["became"]

def test(source, case, reject):
    with tempfile.TemporaryDirectory() as directory:
        path=Path(directory)/"sample.lsrk"
        path.write_text(focused(source,case=case))
        p=subprocess.run([os.environ["LASER"],"test",path,*OPTIONS],
                         capture_output=True,text=True,timeout=7500)
        result=complete(p.stdout,path,reject)
        assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
        assert bool(p.returncode)==reject and result["failed"]==int(reject), (case,result)
        assert result["passed"]==int(not reject)
        if case=="short_stack" and reject:
            failure,=result["failures"]
            assert "precondition failed on `cr_gate_walk`" in failure["pilot"]
            for arm in ("native-o3","native-asan-ubsan"):
                assert failure[arm]=="test_cr_short_stack 4 0"

def variants(row):
    file,line,old,new=key(row)
    original=Path(file).read_text()
    lines=original.splitlines(keepends=True)
    source_line=row["source"]
    if (file,line,old)==("lib.lsrk",77,"(changed>>32)>2"):
        # Same full-table refusal, now before writing a full-width counter.
        assert source_line=="if (changed>>32)>2: return -3"
        source_line,old="if not found: return -3","not found"
    if file=="components.lsrk" and source_line=="if start>=parents.len: return false":
        # A malformed source used to return false from a single-slot
        # search. In the worklist it must skip that slot and keep going.
        source_line,old,new="if arm>=parents.len: continue","continue","return false"
    if file=="components.lsrk" and source_line=="if parent<parents.len and work[defs+parent]==0:":
        source_line="if parent<parents.len:"
    if lines[line-1].strip()!=source_line:
        # Relocate historical sites when declarations have moved.
        (line,)=[i for i,s in enumerate(lines,1) if s.strip()==source_line]
    target=lines[line-1]
    assert target.strip()==source_line
    # kmutate reports a line but no column. Exercise each possible token.
    pattern=re.escape(old)
    if old in ("<",">"):
        pattern=r"(?<![<>-])"+pattern+r"(?![<>=])"
    if old.isalpha():
        pattern=r"\b"+pattern+r"\b"
    for hit in re.finditer(pattern,target):
        lines[line-1]=target[:hit.start()]+new+target[hit.end():]
        yield file,line,hit.start(),original,"".join(lines)

def denied_push(original, changed, marker, call):
    # Simulate allocation refusal at exactly this push, on the same
    # valid graph before and after mutation. A removed push has no
    # occurrence to replace in the mutant.
    assert original.count(marker)==1
    def program(body):
        injected=body.replace(marker,"false")
        return source.replace(original,injected,1)+"\npub fn test_cr_deny() -> bool:\n\treturn not "+call+"\n"
    test(program(original),"deny",False)
    test(program(changed),"deny",True)

def check(item):
    file,line,column,original,changed=item
    assert source.count(original)==1
    if file=="gate_state.lsrk" and line==21:
        # The five-word stack must fail its entry contract. With the
        # weakened guard it reaches the inner request for more space.
        probe=Path("oracle/short-stack.lsrk").read_text()
        test(source+probe,"short_stack",True)
        test(source.replace(original,changed,1)+probe,"short_stack",False)
    elif file=="components.lsrk" and line in (64,79,114):
        marker={64:"nodes.push(CrPath(id:, arm:, link: work[bucket]))",
                79:"pending.push(CrPath(id:, arm: next, link: 0))",114:"links.push(head)"}[line]
        first="true" if line==79 else "false"
        denied_push(original,changed,marker,
            f"cr_scope_graph(inspect: false, first: {first}, opening: true, width: 8, through: 1)")
    else:
        test(source.replace(original,changed,1),"mut_"+Path(file).stem,True)
    return file,line,column

source=replay(join())
samples=list(rows("mutation-samples.tsv"))
reaudit=list(rows("mutation-reaudit.tsv"))
third=list(rows("mutation-update3.tsv"))
current=list(rows("mutation-update4.tsv"))
added=list(rows("mutation-update6.tsv"))
# Update 7 resweeps the new pages module and two modules with new tests.
seventh=list(rows("mutation-update7.tsv"))
reasons=list(rows("mutation-survivors.tsv"))
assert all(r["reason"].strip() for r in reasons)
equivalent={key(r) for r in reasons}
survivors=[r for r in samples+reaudit+third+current+added+seventh if r["result"]=="SURVIVED"]
assert equivalent <= {key(r) for r in survivors}
old_files={r["file"] for r in current}
new_files={r["file"] for r in added}
assert not old_files & new_files
resweep={r["file"] for r in seventh}
assert resweep - old_files - new_files == {"pages.lsrk"}
assert old_files | new_files | resweep == set(Path("order").read_text().split())
for campaign in (samples, reaudit, third, current, added, seventh):
    if campaign is added:
        # The sampler exhausted all 28 possible faults in gate_state.
        assert Counter(r["file"] for r in campaign)=={"initializers.lsrk":40,"memo.lsrk":40,"gate_state.lsrk":28}
    elif campaign is seventh:
        assert Counter(r["file"] for r in campaign)=={"pages.lsrk":40,"forest.lsrk":40,"mounted.lsrk":40}
    else:
        assert Counter(r["file"] for r in campaign)=={f:40 for f in old_files}
    if campaign is current or campaign is added or campaign is seventh:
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
    third_sha256=hashlib.sha256(Path("mutation-update3.tsv").read_bytes()).hexdigest(),
    third=Counter(r["result"] for r in third),
    update6_sha256=hashlib.sha256(Path("mutation-update6.tsv").read_bytes()).hexdigest(),
    update6=Counter(r["result"] for r in added),
    update7_sha256=hashlib.sha256(Path("mutation-update7.tsv").read_bytes()).hexdigest(),
    update7=Counter(r["result"] for r in seventh),
    sweep_pins=json.loads(Path("mutation-pins.json").read_text()),
    contract_probe_sha256=hashlib.sha256(Path("oracle/short-stack.lsrk").read_bytes()).hexdigest(),
    current_sha256=hashlib.sha256(Path("mutation-update4.tsv").read_bytes()).hexdigest(),
    current=Counter(r["result"] for r in current),
    equivalent_per_run=[sum(r["result"]=="SURVIVED" and key(r) in equivalent for r in run)
                        for run in (samples, reaudit, third, current, added, seventh)],
    original=Counter(r["result"] for r in samples),
    files=len(old_files | new_files | resweep),
    equivalent=len(equivalent), newly_rejected=changed, token_replays=len(cases))))
