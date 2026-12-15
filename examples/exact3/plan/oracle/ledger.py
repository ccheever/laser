"""Refresh the aggregate from successful, pinned writer receipts between full runs."""
import json
import os
from pathlib import Path
import groups

if 'RUST_TREE' not in os.environ:
    os.environ['RUST_TREE']=str(Path(os.environ['LANE_ROOT'])/'rust')
root = groups.src
lead = json.loads((root/'evidence.json').read_text())
assert lead['ok'], 'No successful lead receipt'
results = {}
for group in groups.landed():
    receipt = root/group/'evidence.json'
    if not receipt.is_file():
        continue
    # The integration boost for envelopes comes from the lead's OUT_DIR
    # comparison. Pair it only with the differential run that supplied it.
    if group=='envelopes':
        writer = lead['groups'][group]['evidence']
    else:
        writer = json.loads(receipt.read_text())
    assert writer['ok'],group
    for pin in ('exact3_pin','compiler_pin'):
        assert writer[pin]==lead[pin],(group,pin)
    if group=='envelopes':
        assert all(lead['files'][k]==3 for k in writer['files'])
        assert len(lead['adapter']['generated'])==3
    results[group]=dict(evidence=writer)
    print(group,groups.supported_files(group,writer))
claims={k:v for k,v in lead['files'].items() if groups.assignment()[k]=='lead'}
groups.aggregate(results,claims)
