from pathlib import Path
from os import environ
s=Path(environ['S'])
(s/'schema.lsrk').write_text('\n'.join(((s if m=='rom' else Path('.'))/(m+'.lsrk')).read_text() for m in Path('modules').read_text().split()))
# The family list is only used by the differential harness.
import json
keys=json.loads((Path(environ['R'])/'kernel/tables/schema.json').read_text())['enums']
(s/'families.rs').write_text('{enums!('+','.join(keys)+');}')
