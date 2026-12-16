"""Collect each assigned path once. Preserve group claims and normalize paths."""
import csv
from collections import Counter
from pathlib import Path
import os

def rows():
    claims={}
    with open('GROUPS.tsv') as stream:
        for item in csv.DictReader(stream,delimiter='\t'):
            owner=Path(item['group'])
            with (owner/'coverage.csv').open() as ledger:
                records=list(csv.DictReader(ledger))
            assert sorted(r['rust_path'] for r in records)==sorted(item['paths'].split(','))
            for r in records:
                name=r['rust_path']
                assert name not in claims
                if owner.name=='storage':
                    r['k_paths']=' '.join(os.path.normpath(owner/p) for p in r['k_paths'].split())
                claims[name]=r
    assert len(claims)==80
    return [claims[p] for p in sorted(claims)]

if __name__=='__main__':
    data=rows()
    with open('coverage.csv','w') as dest:
        out=csv.DictWriter(dest,fieldnames=list(data[0]),lineterminator='\n')
        out.writeheader()
        out.writerows(data)
    totals=Counter()
    lines=Counter()
    for r in data:
        key=r['status'],r['rung']
        totals[key]+=1
        lines[key]+=int(r['rust_lines'])
    print(totals,lines,sum(lines.values()))
