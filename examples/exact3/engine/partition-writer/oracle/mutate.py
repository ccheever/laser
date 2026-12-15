"""Rejoin the mutated copy and replay exactly the saved tests and data."""
import os,subprocess,tempfile
from pathlib import Path
from join import source

tests=(Path(os.environ['PW_WORK'])/'vectors.lsrk').read_text()
with tempfile.TemporaryDirectory() as work:
    target=Path(work)/'mutant.lsrk'
    target.write_text(source()+'\n'+tests)
    raise SystemExit(subprocess.call([os.environ['LASER'],'test',target]))
