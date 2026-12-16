"""Compare original and forwarded suites using their test identities, not exit codes alone."""
import re
from pathlib import Path
from integration import sections, totals
from stock_cases import failures

def outcome(log, status):
    counts=totals(log)
    failed=failures(log)
    suites=sorted(part.splitlines()[0].split(' (')[0].strip() for part in sections(log)
                  if 'test result:' in part)
    expected=sum(counts.values())
    valid=bool(expected and counts.get('passed') and suites and
               ((status==0 and not failed) or (status==101 and failed)))
    # Never excuse a compiler, executable, doctest or runner failure as a test failure.
    if re.search(r'(?m)^error(?:\[.*?\])?: (?:could not compile|could not execute|doctest failed|test failed to run|process didn.t exit)',log):
        valid=False
    if any('test result:' not in section for section in sections(log)): valid=False
    return dict(valid=valid,failures=failed,suites=suites,total=expected)

def pair(stock,linked):
    def names(row): return set(map(tuple,row['failures']))
    new=sorted(names(linked)-names(stock))
    missing=sorted(names(stock)-names(linked))
    same=stock['suites']==linked['suites'] and stock['total']==linked['total']
    ok=stock['valid'] and linked['valid'] and same and not new and not missing
    return dict(ok=ok,same_suites=same,linked_only=new,stock_only=missing)

def accept(report):
    results=report['targets']
    pairs={}
    for stock,linked in [('stock','linked'),('stock-dependent','dependent')]:
        pairs[linked]=pair(results[stock]['run'],results[linked]['run'])
    report['comparisons']=pairs
    skip=results['linked']['skip']
    return all(row['ok'] for row in pairs.values()) and bool(skip['refused']) and not (
        set(skip['answer_only'])!=set(skip['refused']) or skip['survived'] or skip['unpaired'] or skip['unaccounted'])

def controls():
    # Same totals with a different failing name must be rejected. Also check
    # early exits, missing suites and a passing comparison of two red suites.
    log='    Running tests/case.rs (bin)\n\nfailures:\n    fixture\n\ntest result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured\n'
    original=outcome(log,101)
    assert pair(original,original)['ok']
    assert not pair(original,outcome(log.replace('fixture','regression'),101))['ok']
    assert not pair(original,outcome(log+'error: could not compile\n',101))['ok']
    assert not pair(original,outcome(log,1))['ok']
    assert not pair(original,outcome(log+log,101))['ok']
