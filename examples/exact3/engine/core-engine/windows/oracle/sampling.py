"""Accept only the reviewed programs with identical published results."""
import csv
from collections import Counter
from pathlib import Path
import subprocess
from build import modules

def read(path):
    with path.open() as stream:
        return list(csv.DictReader(stream, delimiter='\t'))

def sample(tmp, rerun=True):
    cmd=['./oracle/mutate.sh',*modules]
    if rerun:
        for module in modules:
            (tmp/(module+'.tsv')).unlink(missing_ok=True)
        subprocess.run(cmd,check=False)
    key=['file','line','was','became']
    equivalent={tuple(r[k] for k in key) for r in read(Path('mutation-survivors.tsv'))}
    expected=Counter(r["file"] for r in read(Path("oracle/mutations.tsv")))
    found=set()
    records=[]
    for module in modules:
        rows=read(tmp/(module+'.tsv'))
        assert len(rows)==expected[module+".lsrk"] and rows
        for row in rows:
            assert row['result'] in ['refused','SURVIVED']
            if row['result']=='SURVIVED':
                found.add(tuple(row[k] for k in key))
            records.append(row)
    assert found==equivalent,(found,equivalent)
    trace='\t'.join(key+['result'])+'\n'
    for record in records:
        trace+='\t'.join(record[k] for k in key+['result'])+'\n'
    (tmp/'mutations.tsv').write_text(trace)
    assert trace==Path('oracle/mutations.tsv').read_text()
    return dict(command=' '.join(cmd),seed=1212,limit_per_file=40,
                sampled=len(records),refused=len(records)-len(found),equivalent=len(found))
