"""Run inside the temporary copy belonging to kmutate."""
import os,subprocess,tempfile
from pathlib import Path
src=Path(os.environ['PW_REPLAY']).read_text()
original=Path(os.environ['PW_ORIGINAL'])
changed=Path(original.name)
before=original.read_text()
assert src.count(before)==1
with tempfile.TemporaryDirectory() as work:
    target=Path(work)/'mutant.lsrk'
    target.write_text(src.replace(before,changed.read_text()))
    raise SystemExit(subprocess.call([os.environ['LASER'],'test',target]))
