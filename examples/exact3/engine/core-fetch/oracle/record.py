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


def record(directory, swept=None):
    """Verify the reports in directory. Files named in swept (all files when
    the directory is a new sweep) take the current compiler; the others keep
    the compiler their committed sample ran under, which stays valid while
    their source hash is unchanged."""
    equivalent = {key(r) for r in rows(Path('mutation-survivors.tsv')) if r['reason'].strip()}
    seen = set()
    report = {}
    saved = Path('oracle/km')
    committed = json.loads((saved/'summary.json').read_text())
    fresh = directory.resolve()!=saved.resolve()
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
        old = committed['files'].get(file.name, {})
        if fresh or (swept is not None and file.stem in swept):
            compiler = os.environ['K_PIN']
        else:
            compiler = old.get('compiler', committed.get('compiler'))
        report[file.name] = dict(sha256=hashlib.sha256(file.read_bytes()).hexdigest(),
                                 sampled=len(faults), refused=refused, equivalent=len(faults)-refused,
                                 compiler=compiler)
    # Rows for vendored files answer audit mutations; kmutate samples only local files.
    assert seen == {k for k in equivalent if '/' not in k[0]}, equivalent - seen
    summary=dict(command='oracle/mutate.sh',seed=1,files=report)
    for field in ('sampled','refused','equivalent'):
        summary[field]=sum(v[field] for v in report.values())
    if fresh or swept is not None:
        (directory/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
        print('Reports written to',directory)
    else:
        assert committed==summary, 'committed kmutate reports do not match the sources'
    print(summary['refused'],'refused,',summary['equivalent'],'equivalent')


if __name__=='__main__':
    # record.py [DIR [FILE...]]: with FILE stems, update DIR's summary for those files.
    record(Path(sys.argv[1]) if len(sys.argv)>1 else Path('oracle/km'), set(sys.argv[2:]) or None)
