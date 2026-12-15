"""Warm mutation runs from committed frames while regenerating the oracle."""
from pathlib import Path
import gzip,shutil
root=Path(__file__).parent
out=Path('faults')
out.mkdir()
shutil.copyfile('joined.lsrk',out/'joined.lsrk')
shutil.copyfile(root/'clauses.bin',out/'clauses.bin')
(out/'trace.bin').write_bytes(gzip.decompress((root/'trace.bin.gz').read_bytes()))
