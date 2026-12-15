from pathlib import Path
from os import environ
s=Path(environ['S'])
(s/'schema.lsrk').write_text('\n'.join(((s if m=='rom' else Path('.'))/(m+'.lsrk')).read_text() for m in Path('modules').read_text().split()))
# The family list is only used by the differential harness.
import json
keys=json.loads((Path(environ['R'])/'kernel/tables/schema.json').read_text())['enums']
(s/'families.rs').write_text('{enums!('+','.join(keys)+');}')
with (s/'schema.lsrk').open('a') as out:
    print(Path('oracle/replay.lsrk').read_text(),file=out)
    rows=(s/'vectors.tsv').read_text().splitlines()
    for i in range(0,len(rows),8):
        print(f'@export_abi\nfn test_sc_vector_{i}() -> bool:\n\tfacets fuel',file=out)
        for record in rows[i:i+8]:
            name,expr=record.split('\t')
            print(f'\tif not ({expr}): return false', file=out)
        print('\treturn true\n',file=out)
