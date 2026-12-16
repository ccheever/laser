"""Accept only reviewed, exactly identified equivalent programs."""
from pathlib import Path
import csv

def classify(path,source):
    with path.open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    with Path('mutation-survivors.tsv').open() as f:
        known=list(csv.DictReader(f,delimiter='\t'))
    assert len(rows)==40,source
    keys=('file','line','was','became')
    for row in rows:
        assert row['file']==source.name
        if row['result']=='refused':
            continue
        assert row['result']=='SURVIVED',row
        match=[x for x in known if all(x[k]==row[k] for k in keys)]
        assert len(match)==1 and match[0]['reason'],row
        assert row['source'].strip()==source.read_text().splitlines()[int(row['line'])-1].strip()
        row['reason']=match[0]['reason']
    return [{k:v for k,v in r.items() if k in (*keys,'result','reason')} for r in rows]
