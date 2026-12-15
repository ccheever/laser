"""Connect each Rust test to its own observed input rows and linked calls."""
from collections import defaultdict
from pathlib import Path
import re


def receipts(work):
    rows=Path('oracle/observed.tsv').read_text().splitlines()
    index={row:i for i,row in enumerate(rows)}
    observed=defaultdict(set)
    hits=defaultdict(set)
    for line in (work/'capture.trace').read_text().splitlines():
        case,row=line.split('\t',1)
        observed[case].add(index[row+'-' if row.endswith(' ') else row])
    for line in (work/'assigned.trace').read_text().splitlines():
        case,entry=line.split('\t')
        hits[case].add(entry)
    targets={}
    found=set()
    for line in (work/'assigned.log').read_text().splitlines():
        name=re.match(r' +Running (tests/\S+\.rs) \(',line)
        if name:
            target=targets['web/'+name[1]]={}
        test=re.match(r'test (\S+) \.\.\. (ok|FAILED|ignored)\b',line)
        if not test: continue
        case,status=test.groups()
        assert case not in found
        found.add(case)
        target[case]=dict(status=status,observed_indexes=sorted(observed[case]),entries=len(hits[case]))
    assert set().union(*observed.values())==set(index.values())
    # Rust may conditionally compile cases on different hosts. Compare
    # the actual discovered names and outcomes with the reference run.
    reference=dict(re.findall(r'(?m)^test (\S+) \.\.\. (ok|FAILED|ignored)\b',
                              (work/'capture.log').read_text()))
    assert found and set(reference)==found
    for cases in targets.values():
        for name,row in cases.items():
            row['reference_status']=reference[name]
    return targets


def module_tests(work):
    def passed(label):
        text=(work/(label+'-web.log')).read_text()
        return sorted(re.findall(r'(?m)^test ((?:head|native_route)::\S+) \.\.\. ok$',text))
    return {label:passed(label) for label in ['stock','linked']}
