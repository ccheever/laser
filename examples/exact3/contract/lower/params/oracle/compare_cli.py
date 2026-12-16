"""Compare two --no-fail-fast logs. Preserve aborted targets and every failure."""
import json
import re
import sys
from pathlib import Path

def read(path):
    log = Path(path).read_text()
    observed = {}
    target = None
    targets = []
    completed = []
    statuses = ['ok','FAILED','ignored']
    for line in log.splitlines():
        m = re.match(r'\s*(?:Running (?:unittests )?|Doc-tests )(\S+)', line)
        if m:
            target = m[1]
        summary = re.match(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',line)
        if summary:
            expected = list(map(int,summary.groups()))
            results = [value for (suite,_),value in observed.items() if suite==target]
            assert [results.count(k) for k in statuses]==expected, (path,target,expected,len(results))
            completed.append(expected)
        result = re.match(r'test (.+?) \.\.\. (ok|FAILED|ignored)(?:, .*)?$', line)
        if result:
            observed[(target, result[1])] = result[2]
        if line.startswith('error: test failed, to rerun pass'):
            targets.append(line.split('pass ')[1].strip('`'))
    totals=[sum(col) for col in zip(*completed)]
    assert observed and completed
    return observed, dict(failed_targets=targets,completed_summaries=len(completed),summary_totals=totals,
        stack_abort='fatal runtime error: stack overflow' in log,
        notes=re.findall(r'apps/notes/app.contract: (\d+ instructions exceed \d+)',log),
        reported={k:list(observed.values()).count(k) for k in statuses})

a,reference = read(sys.argv[1])
b,adapter = read(sys.argv[2])
names = sorted(set(a)|set(b))
rows = [(*k, a.get(k,'unreported'), b.get(k,'unreported')) for k in names
        if 'FAILED' in [a.get(k),b.get(k)] or a.get(k)!=b.get(k)]
print(json.dumps(dict(reference=reference, adapter=adapter,
    differing_results=sum(x!=y for _,_,x,y in rows),
    columns=['target','test','reference','adapter'], failures_and_differences=rows), indent=2))
if any(x!=y for _,_,x,y in rows) or reference['failed_targets']!=adapter['failed_targets']:
    sys.exit(1)
