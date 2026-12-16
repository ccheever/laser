"""Build the one-turn owner and check separate sessions and retirement."""
import os
from pathlib import Path
import subprocess
import tempfile

def check_owner(run, work, laser):
    owner=Path('terminal_reload.lsrk').read_text().splitlines()[0]+'\n'+Path('journal.lsrk').read_text()+Path('owner.lsrk').read_text()
    (work/'journal.lsrk').write_text(owner)
    (work/'journal').mkdir(exist_ok=True)
    run(1,laser,'build','journal.lsrk','--release','--lean','--owner','CpDataJournal',
        '--symbol-prefix','cp_data_journal_','--emit-abi','journal','--static-lib','journal/libjournal.a')
    (work/'owner.rs').write_text(Path('oracle/owner.rs').read_text())
    run(2,'rustc','--edition=2021','-O','owner.rs','-Lnative=journal','-lstatic=journal','-o','owner')
    run(2,'./owner')

if __name__=='__main__':
    with tempfile.TemporaryDirectory() as tmp:
        check_owner(lambda rung,*cmd:subprocess.run(cmd,cwd=tmp,check=True),Path(tmp),os.environ['LASER'])
