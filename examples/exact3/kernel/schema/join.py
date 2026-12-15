from pathlib import Path
from os import environ
s=Path(environ['S'])
(s/'schema.lsrk').write_text('\n'.join((Path(m+'.lsrk')).read_text() for m in Path('modules').read_text().split()))
