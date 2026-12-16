"""Reference-relative comparisons do not give credit for an incomplete run."""
from collections import Counter
import re

def finished(log,ok,passed,failed):
    # A suite error is comparable only if all failures were reported tests.
    totals=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed;',log)
    return (bool(passed) and sum(int(p) for p,_ in totals)==len(passed)
            and sum(int(f) for _,f in totals)==len(failed) and ok==bool(not failed)
            and 'process didn\'t exit successfully' not in log
            and not re.search(r'^error(?:\[|: could not compile)',log,re.M))

def comparison(stock,actual):
    a=Counter(stock['tests']+stock['failed'])
    b=Counter(actual['tests']+actual['failed'])
    before=set(stock['failed'])
    after=set(actual['failed'])
    return dict(common=sorted(before & after),integrated_only=sorted(after-before),
                stock_only=sorted(before-after),same_total=sum(a.values())==sum(b.values()),
                same_tests=a==b,matched=a==b and before==after,
                ok=bool(stock['finished'] and actual['finished'] and a==b and after<=before
                        and not actual['missing'] and actual.get('adapter_results',{}).get('ok',True)))

def repeat_match(rows):
    # All six trials must complete. A different failure at an earlier
    # assertion in the same test is not explained by a stock M4 failure.
    if Counter((r['pair'],r['arm']) for r in rows)!=Counter(
            (i,arm) for i in range(3) for arm in ('stock','integrated')): return False
    failed={'stock':set(),'integrated':set()}
    for row in rows:
        if row['ok']: continue
        why=[line for line in row['diagnostics'] if line.startswith(('M3:', 'M4:'))]
        if not why:return False
        failed[row['arm']].update(why)
    return failed['integrated']<=failed['stock']
