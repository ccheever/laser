"""Expose the pinned inventory to its original Rust summary and to K."""
import json
import os
from pathlib import Path
import re
import subprocess

root=Path(os.environ['RUST_TREE'])/'engine/api'
s=Path(os.environ['EA_BUILD'])
source=(root/'tests/completions/inventory.rs').read_text()
decls=source[source.index('#[derive'):source.index('pub fn root')]
receivers=(root/'tests/completions/receivers.rs').read_text()
compare=receivers[receivers.index('pub fn compare('):receivers.index('#[test]',receivers.index('pub fn compare('))]
summary=source[source.index('pub fn summary'):source.index('#[test]')]
(s/'stock_inventory.rs').write_text('use serde::Deserialize;\nuse std::collections::{BTreeMap,BTreeSet};\n'+decls+summary+compare)
# The pinned table uses one line per value, quoted strings, lists, integers
# and three inline booleans. Require an exact match to TOML when available.
text=(root/'tables/completions.toml').read_text()
table={'row':[]}
for raw in text.splitlines():
    line=raw.strip()
    if not line or line.startswith('#'): continue
    if line=='[[row]]':
        record={}
        table['row'].append(record)
    elif line in ('[family]','[configuration]'):
        record=table[line[1:-1]]={}
    else:
        key,value=line.split(' = ',1)
        key=key.strip('"')
        assert key not in record
        if key=='compares':
            value=re.sub(r'(session|generation|owner) = ',r'"\1": ',value)
        record[key]=json.loads(value)
try:
    import tomllib
except ModuleNotFoundError:
    pass
else:
    assert tomllib.loads(text)==table

subprocess.run(['python3','oracle/link.py','vectors.artifacts','inventory','inventory','serde','serde_json'],check=True)
(s/'inventory_tests.lsrk').write_bytes(subprocess.check_output([s/'inventory'],input=json.dumps(table).encode()))
(s/'receiver_tests.lsrk').write_bytes(subprocess.check_output([s/'inventory','receivers'],input=json.dumps(table).encode()))
