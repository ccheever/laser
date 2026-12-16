"""Audit the sample against its sources and the equivalent-change ledger."""
import csv
import hashlib
import json
import sys
import os
from pathlib import Path


def rows(file):
    with file.open() as stream:
        return list(csv.DictReader(stream, delimiter='\t'))


def key(row):
    return tuple(row[k] for k in ('file','line','was','became'))


def record(directory):
    equivalent = {key(r) for r in rows(Path('mutation-survivors.tsv')) if r['reason'].strip()}
    seen = set()
    report = {}
    saved = Path('oracle/km')
    for file in sorted(Path('.').glob('*.lsrk')):
        sample = directory / (file.stem+'.tsv')
        faults = rows(sample)
        assert len(faults)==40, file
        lines = file.read_text().splitlines()
        refused = 0
        for row in faults:
            assert row['file']==file.name
            assert lines[int(row['line'])-1].strip()==row['source'].strip(), row
            if row['result']=='refused':
                refused += 1
            else:
                assert row['result']=='SURVIVED' and key(row) in equivalent, row
                seen.add(key(row))
        report[file.name] = dict(sha256=hashlib.sha256(file.read_bytes()).hexdigest(),
                                 sampled=len(faults), refused=refused, equivalent=len(faults)-refused)
    # Rows for vendored files answer audit mutations; kmutate samples only local files.
    assert seen == {k for k in equivalent if '/' not in k[0]}, equivalent - seen
    summary=dict(command='oracle/mutate.sh',seed=1,compiler=os.environ['K_PIN'],files=report)
    for field in ('sampled','refused','equivalent'):
        summary[field]=sum(v[field] for v in report.values())
    if directory.resolve()==saved.resolve():
        assert json.loads((saved/'summary.json').read_text())==summary
    else:
        (directory/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
        print('Reports written to',directory)
    print(summary['refused'],'refused,',summary['equivalent'],'equivalent')


if __name__=='__main__':
    record(Path(sys.argv[1]) if len(sys.argv)>1 else Path('oracle/km'))
