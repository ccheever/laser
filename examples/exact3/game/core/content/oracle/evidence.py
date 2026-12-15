"""Issue the receipt only after unmodified tests and the replay agree."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re

group = Path(os.environ["GROUP"])
receipt=json.loads(Path("differential.json").read_text())
assert Path('vectors').read_bytes()==Path('adapter-vectors').read_bytes()
receipt['rung2']['native_decimal_calls']=int(Path("decimal.count").read_text())
assert receipt['rung2']['native_decimal_calls']==16384
receipt["rung2"]["isolated_bounds_checks"]=int(Path("bounds.count").read_text())
receipt["rung2"]["isolated_bounds_mutations"]=2
totals={}
for package in ['exact-game-core','exact-game-scene']:
    log=Path(package+'.log').read_text()
    counts=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;',log)
    assert counts and sum(int(a) for a,b in counts)>0
    totals[package]={'passed':sum(int(a) for a,b in counts),
                     'ignored':sum(int(b) for a,b in counts),'failed':0}
core=Path("exact-game-core.log").read_text()
calls={}
for line in Path("content.calls").read_text().splitlines():
    case, _, entry = line.rpartition(" ")
    calls[case.split("::")[-1]]=entry
tests={}
trace={}
for row in csv.DictReader((group/'coverage.csv').open()):
    path=row['rust_path']
    source=Path(os.environ['RUST_TREE'])/path
    assert len(source.read_text().split('\n'))==int(row['rust_lines'])
    if row['kind']!='test':
        continue
    cases=re.findall(r'#\[test\]\s*(?:#\[[^\n]+\]\s*)*fn (\w+)\(',source.read_text())
    assert cases
    for name in cases:
        assert re.search(r'^test (?:\w+::)*'+name+r'(?: - should panic)? \.\.\. ok$',core,re.M), name
    tests[path]=len(cases)
    trace[path]={"reached_k":sum(name in calls for name in cases),
                 "no_observed_call":[name for name in cases if name not in calls]}
receipt["rung3"]={
    "command":"cargo test --offline --locked -p <package> -- --test-threads=2",
    "packages":totals,"assigned_tests":tests,"runtime_trace":trace,
    "adapter_vector_rows":len(Path("vectors").read_text().splitlines()),
    "scope":"Runtime calls for the subsets documented in README.md. Other game core owners and generic callbacks remain Rust."}
receipt['sha256']={name:hashlib.sha256(Path(name).read_bytes()).hexdigest() for name in ('vectors','content.lsrk')}
assert receipt['compiler']==Path('compiler-pin').read_text().strip()
(group/"evidence.json").write_text(json.dumps(receipt,indent=2)+'\n')
print(receipt['rung3'])
