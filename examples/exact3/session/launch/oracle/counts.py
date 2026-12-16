"""Use each libtest summary's own failure list, even inside a parent panic."""
import re


def totals(stdout):
    pattern = re.compile(
        r"^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; "
        r"\d+ measured; (\d+) filtered out;", re.M)
    def empty():
        return dict(passed=0,failed=0,ignored=0,cases_failed=[])
    full, children = empty(), empty()
    start=0
    for m in pattern.finditer(stdout):
        passed,failed,ignored,filtered=map(int,m.groups())
        result=children if filtered else full
        result['passed']+=passed
        result['failed']+=failed
        result['ignored']+=ignored
        if failed:
            block=stdout[start:m.start()].rsplit('\nfailures:\n',1)[-1]
            names=re.findall(r'^    (\S+)$',block,re.M)
            assert len(names)==failed,(names,failed)
            result['cases_failed'].extend(names)
        start=m.end()
    for group in (full,children):
        group['cases_failed'].sort()
    if any(children.values()):
        full['nested']=children
    return full
