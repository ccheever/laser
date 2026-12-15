"""Use the tests as executable input recipes including callbacks and allocators."""
from collections import Counter
from pathlib import Path
import hashlib, json, os, re

d=Path(os.environ['S'])
def cases(log):
    # Cargo may interleave tests and move doctests to a different source line.
    report=Counter()
    for line in log.read_text().splitlines():
        m=re.fullmatch(r'test (.*?) \.\.\. (ok|ignored).*',line)
        if m:
            name=re.sub(r' \(line [0-9]+\)','',m[1])
            report[(name,m[2])]+=1
    counts=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;',log.read_text())
    for i,status in enumerate(('ok','ignored')):
        assert sum(int(c[i]) for c in counts)==sum(n for (_,v),n in report.items() if v==status),log
    return report

results={}
for pkg in ['exact-game-asset','exact-game-clips']:
    ref=cases(d/('stock-'+pkg+'.log'))
    actual=cases(d/(pkg+'.log'))
    assert ref and ref==actual,(ref-actual,actual-ref)
    rows=sorted(ref.elements())
    (d/(pkg+'.cases')).write_text(json.dumps(rows,indent=2))
    results[pkg]=dict(passed=sum(v=='ok' for _,v in rows),ignored=sum(v=='ignored' for _,v in rows),
                      case_sha256=hashlib.sha256(json.dumps(rows).encode()).hexdigest())
expected={k:int.from_bytes(bytes.fromhex(row)[:4 if k=="motion_counts" else 8],"little") for k,row in (line.split() for line in (d/"vectors").read_text().splitlines()) if k in ("verdicts","model_verdicts","motion_counts")}
assert list(map(int,(d/"example.log").read_text().split()))==[expected[k] for k in ("verdicts","model_verdicts","motion_counts")]
print(json.dumps(results))
