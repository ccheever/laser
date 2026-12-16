"""Summarize raw kmutate results after inspecting and documenting survivors."""
import csv
import io
import json
from pathlib import Path
import sys
from sweep import here, root, group, identity, digest, validate

fields = ['file','line','was','became','result','reason']
with (group/'mutation-survivors.tsv').open() as stream:
    reasons = list(csv.DictReader(stream, delimiter='\t'))
output = io.StringIO()
writer = csv.DictWriter(output, fields, delimiter='\t', lineterminator='\n')
writer.writeheader()
report = identity()
counts = {}
for file in report['files']:
    path = Path(sys.argv[1])/(Path(file).stem+'.tsv')
    with path.open() as stream:
        sample = list(csv.DictReader(stream, delimiter='\t'))
    assert 0<len(sample)<=40, file
    for row in sample:
        assert row['result'] in ('SURVIVED','refused'), row
        assert row['file']=='values/'+file
        assert row['source']==(root/row['file']).read_text().splitlines()[int(row['line'])-1].strip()
        entry = {key:row[key] for key in fields[:-1]}
        entry['reason'] = '-'
        if row['result']=='SURVIVED':
            reason = next((r for r in reasons if all(r[k]==row[k] for k in fields[:-1])),None)
            assert reason, row
            entry['reason'] = reason['reason']
        writer.writerow(entry)
    counts[file] = dict(sample=len(sample),refused=sum(row['result']=='refused' for row in sample))
tsv = output.getvalue().encode()
report.update(counts=counts,sample_sha256=digest(tsv))
(here/'kmutate.tsv').write_bytes(tsv)
(here/'sweeps.json').write_text(json.dumps(report,indent=2)+'\n')
validate()
