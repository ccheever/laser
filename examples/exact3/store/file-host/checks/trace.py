"""List test cases with observed K calls after a single group integration."""
import csv
import json
import os
from pathlib import Path
import re
import sys

g=Path(sys.argv[1])
work=Path(os.environ['CARGO_TARGET_DIR'])/'file_host_groups'/g/'fh'
log=(work/'exact-store-file-host.log').read_text()
tested={name:status for name,status in re.findall(r'^test (\S+) \.\.\. (ok|ignored|FAILED)',log,re.M)}
seen={line.split(' fh_',1)[0] for line in (work/'calls.txt').read_text().splitlines()}
# The held-request threshold test exercises debt directly. Its core
# omission control proves the call even though no Disk was constructed.
if g.name=='disk':
    core=json.loads(Path('core/evidence.json').read_text())
    local=json.loads((g/'evidence.json').read_text())
    assert not core.get('failure') and not local.get('failure')
    assert all(core[k]==local[k] for k in ('rust_pin','compiler_pin','compiler_sha256','host','rustc'))
    audit=core['rung3']['bypass']
    if audit['rejected']['fh_light']=='changed outcome':
        seen.add(audit['witnesses']['fh_light'])
        print('core witness',audit['witnesses']['fh_light'])
for row in csv.DictReader((g/'coverage.csv').open()):
    # Four r4_tests files retain the src kind from the inventory,
    # but are nested under a cfg(test) module in native/mod.rs.
    nested='/head_sync_tests/r4_tests/' in row['rust_path']
    if row['kind']!='test' and not nested:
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
    # An include is part of this file. Direct declarations cannot
    # prove replay for a suite spliced into the same test binary.
    for rel in re.findall(r'include!\("([^"]+)"\)',text):
        included=(file.parent/rel).read_text()
        if '#[test]' in included or 'include!' in included:
            print('  included suite requires its own trace',rel)
            assert row['status']!='replayed',file
    marks=text.count('#[test]')
    print(row['rust_path'],hits,'with observed K calls of',marks,'literal #[test] declarations')
    if row['status']=='replayed':
        assert hits==marks==len(tests)>0,file
