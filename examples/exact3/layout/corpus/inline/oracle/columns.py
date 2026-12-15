from collections import defaultdict
from pathlib import Path
import json
import lzma
import struct
from vectors import raw


def columns():
    inputs=defaultdict(list)
    for line in lzma.open('oracle/columns.jsonl.xz'):
        group,i,record=json.loads(line)
        assert i==len(inputs[group])
        inputs[group].append(struct.pack('<%dI'%len(record),*record))
    suite=Path('oracle/tree.lsrk').read_text()
    for group,records in inputs.items():
        for i in range(0,len(records),12):
            data=raw(b''.join(records[i:i+12]))
            suite+=f'\npub fn test_lc_cols_{group}_{i}() -> bool:\n\tfacets fuel\n\treturn lci_columns(group: {group}, first: {i}, data: {data})\n'
    return suite
