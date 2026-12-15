"""Publish counts only after every independent check succeeded."""
import csv
import hashlib
import json
import os
import platform
import re
import subprocess
from pathlib import Path

group=Path(__file__).resolve().parents[1]
def pin(name,key):
    return os.environ.get(key) or (Path(os.environ["KPORT"])/(name+"-pin")).read_text().strip()
def match(file,pattern):
    return tuple(map(int,re.search(pattern,Path(file+".log").read_text()).groups()))
def cargo_tests(file):
    log=Path(file+".log").read_text()
    assert "FAILED" not in log and "test result: ok." in log
    return sum(map(int,re.findall(r"test result: ok\. (\d+) passed",log)))

approved,total,residual=match("build",r"(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual")
assert total==approved+residual and match("wasm",r"LEAN (\d+)/(\d+)")==(approved,total)
tests,n=match("test",r"(\d+)/(\d+) passed")
assert "Native -O3 == ASan/UBSan == Pilot" in Path("test.log").read_text()
calls,windows=match('replay',r'Wasm matched (\d+) calls and (\d+) windows')
limits,=match('replay',r'Capacity checks (\d+)')
assert tests==n==calls+3 and windows*5==Path('clauses.bin').stat().st_size
assert limits>calls and (group/'oracle/capacity.sha256').read_text().strip() in Path('replay.log').read_text()
seen,distinct=match('harvest',r'harvest (\d+) parser calls (\d+) distinct')
assert match('corpus',r'Full corpus matched (\d+)')==(distinct,)
seeded,designed=match('semantic',r'Semantic mutations refused (\d+) of (\d+)')
assert seeded==designed and designed>0
syntax=cargo_tests('capture')
total_tests=cargo_tests('integrated')
assert syntax==167 and total_tests==syntax+1
assert "allowlist_regressions.rs" in Path("integrated.log").read_text()
mutations=[]
for source in (group/"sources.txt").read_text().splitlines():
    with open(f'faults/mutations/{source}.tsv') as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert len(rows)==1 and rows[0]['result']=='refused',rows
    changes=rows[0]
    mutations.append({k:changes[k] for k in ['file','line','was','became']})
# A compiler or harness error is not a rejection of a seeded fault.
changed=list(Path("faults/changes").glob("*/compare.log"))
assert len(changed)==len(mutations)+1,len(changed)
assert sum("Wasm matched" in f.read_text() and "AssertionError" not in f.read_text()
           and "RuntimeError" not in f.read_text() for f in changed)==1
for f in changed:
    log=f.read_text()
    assert "AssertionError" in log or "RuntimeError" in log or "Capacity checks" in log,log[-500:]

result={
    "compiler_pin":pin("compiler","K_PIN"), "exact3_pin":pin("exact3","EXACT3_PIN"),
    "rustc":subprocess.check_output(["rustc","--version"],text=True).strip(),
    "host":platform.platform(),
    "module_sha256":hashlib.sha256(Path("joined.lsrk").read_bytes()).hexdigest(),
    "rungs":{
        "1":{"commands":[line for line in (group/"check.sh").read_text().splitlines() if '"$LASER" build' in line],
             "approved":approved,"sites":total,"residual":residual},
        "2":{"commands":["cargo build --offline --locked --release -p contract-syntax","./clauses",
                        "python3 oracle/harvest.py","source oracle/diff.sh","python3 oracle/corpus.py",
                        "python3 oracle/frozen.py","node oracle/wasm.js","laser test tests.lsrk",
                        "source oracle/mutate.sh","python3 oracle/semantic.py"],
             "harvest_tests":syntax,"parser_calls":seen,"distinct_parser_sources":distinct,
             "focused_sources":len(Path('expected').read_bytes().splitlines()),
             "tests":tests,"trace_calls":calls,"clause_windows":windows,
             "wasm_calls":calls+windows,"wasm_capacity":limits,
             "mutations_refused":len(mutations)+seeded,"semantic_seeds":seeded,
             "kmutate_files":len(mutations),"mutations":mutations},
        "3":{"commands":["source oracle/adapter/run.sh",
                         "cargo test --offline --locked --no-fail-fast -p contract-syntax -p contract-validate"],
             "contract-syntax":syntax,"contract-validate":total_tests-syntax}
    }
}
(group/"evidence.json").write_text(json.dumps(result,indent=2)+"\n")
print('Evidence',tests,'three-arm tests,',len(mutations)+seeded,'faults rejected,',total_tests,'integrated tests')
