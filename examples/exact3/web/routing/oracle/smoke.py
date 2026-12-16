"""The short sweep must reject at least two edits per file.

A separately proven equivalent never counts as a refusal. Match it by
source hash and full edit identity, including the original line text.
"""
from collections import Counter
from pathlib import Path
import csv, hashlib, json


def check(rows):
    with open('mutation-survivors.tsv') as stream:
        justified={(r['file'],r['line'],r['was'],r['became']) for r in csv.DictReader(stream,delimiter='\t')
                   if r['seed']=='1212' and r['reason'].strip()}
    digests=json.loads(Path('mutation-summary.json').read_text())['sources']
    refused=Counter()
    equivalents=0
    for row in rows:
        source=Path(row['file'])
        if row['result']=='refused':
            refused[source.name]+=1
            continue
        key=tuple(row[field] for field in ('file','line','was','became'))
        assert row['result']=='SURVIVED' and key in justified,row
        assert hashlib.sha256(source.read_bytes()).hexdigest()==digests[source.name]['sha256']
        assert source.read_text().splitlines()[int(row['line'])-1].strip()==row['source']
        justified.remove(key)
        equivalents+=1
    assert all(refused[r['file']]>=2 for r in rows)
    return dict(seed=1212,files=len(refused),refused=sum(refused.values()),equivalent=equivalents)
