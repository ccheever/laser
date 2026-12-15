"""List test cases with observed K calls after a single group integration."""
import csv
import os
from pathlib import Path
import re
import sys

g=Path(sys.argv[1])
work=Path(os.environ['CARGO_TARGET_DIR'])/'file_host_groups'/g/'fh'
log=(work/'exact-store-file-host.log').read_text()
tested={name:status for name,status in re.findall(r'^test (\S+) \.\.\. (ok|ignored|FAILED)',log,re.M)}
seen={line.split(' fh_',1)[0] for line in (work/'calls.txt').read_text().splitlines()}
for row in csv.DictReader((g/'coverage.csv').open()):
    if row['kind']!='test':
        continue
    file=Path(os.environ['RUST_TREE'])/row['rust_path']
    text=file.read_text()
    tests=re.findall(r'#\[test\]\s*(?:#\[[^\]]*\]\s*|//[^\n]*\n\s*)*(?:pub )?fn (\w+)',text)
    hits=0
    for short in tests:
        matches=[t for t in tested if t.split('::')[-1]==short]
        if len(matches)==1 and tested[matches[0]]=='ok' and matches[0] in seen:
            hits+=1
        else:
            print('  unmatched',file.name,short)
    marks=text.count('#[test]')
    print(row['rust_path'],hits,'with observed K calls of',marks,'literal #[test] declarations')
    if row['status']=='replayed':
        assert hits==marks==len(tests)>0,file
