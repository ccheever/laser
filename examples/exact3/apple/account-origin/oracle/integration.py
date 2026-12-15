import re
from pathlib import Path
import os
from adapter.install import install

def tests(crate,work,cargo):
    trace=install(crate,work)
    original=Path(os.environ['RUST_TREE'])/'apple/account-origin'
    for p in (original/'tests').rglob('*.rs'):
        assert p.read_bytes()==(crate/p.relative_to(original)).read_bytes()
    for p in (original/'src').glob('*.rs'):
        text=p.read_text()
        if '#[cfg(test)]' in text: text=text[text.index('#[cfg(test)]'):]
        elif p.name!='ffi_tests.rs': continue
        assert text in (crate/'src'/p.name).read_text()
    output=cargo('test','--no-fail-fast')
    (work/'integrated.log').write_text(output)
    names=set(re.findall(r'^test (\S+) \.\.\. ok$', output,re.M))
    calls={}
    for flag in trace.iterdir():
        name,entry=flag.name.rsplit('--',1)
        calls.setdefault(name,set()).add(entry)
    assert calls and names & calls.keys()
    cases={name:sorted(calls.get(name,())) for name in sorted(names)}
    counts=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',output)
    assert len(names)==sum(int(n) for n,_,_ in counts)
    return dict(passed=len(names),ignored=sum(int(i) for _,_,i in counts),
                reached=sum(bool(entries) for entries in cases.values()),calls=cases)

def swift(work,cargo):
    from swift import run_swift
    output=run_swift(work,cargo)
    cases=sorted(re.findall(r'^test (\S+) \.\.\. ok$',output,re.M))
    assert cases
    return cases
