"""Compare the actual tests in both suites, including the failing test names."""
from collections import Counter
from pathlib import Path
import json, re

def read(name):
    log=Path(name+'.log').read_text()
    counts=[tuple(map(int,m)) for m in re.findall(
        r'^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',log,re.M)]
    assert counts,name
    tests=Counter(re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)\b',log,re.M))
    assert tests and not re.search(r'could not compile|error: linking|error\[',log),name
    failed=sorted(test for (test,status),n in tests.items() if status=='FAILED' for _ in range(n))
    assert sum(n[1] for n in counts)==len(failed),(name,failed,counts)
    code=int(Path(name+'.rc').read_text())
    assert code==(101 if failed else 0),(name,code,failed)
    return tests,sorted(counts),failed

results={}
for profile in ['debug','release']:
    for package in ['exact-game-core','exact-game-physics-kinematic']:
        name=profile+'-'+package
        base,totals,expected=read('stock-'+name)
        actual,other,observed=read(name)
        same=base==actual and totals==other and expected==observed
        results[name]=dict(stock=expected,linked=observed,matched=same)
        print(name,'matched stock' if same else 'DIFFERENT','failures',expected,observed)
        if not same:
            print('missing',base-actual,'extra',actual-base)
            Path('integration.failed').touch()
Path('profiles.json').write_text(json.dumps(results,indent=2)+'\n')
