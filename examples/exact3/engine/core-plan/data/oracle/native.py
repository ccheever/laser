"""Build the one-turn owner and check separate sessions and retirement."""
import os
from pathlib import Path
import subprocess
import tempfile

def check_owner(run, work, laser, limited=False):
    def execute(rung,*cmd):
        run(rung,*cmd,cwd=work)
    owner=Path('terminal_reload.lsrk').read_text().splitlines()[0]+'\n'+Path('journal.lsrk').read_text()+Path('owner.lsrk').read_text()
    if limited:
        owner=owner.replace('writes: Arena[u32]=arena_new(0)','writes: Arena[u32]=arena_new(16)')
    (work/'journal.lsrk').write_text(owner)
    (work/'journal').mkdir(exist_ok=True)
    execute(1,laser,'build','journal.lsrk','--release','--lean','--owner','CpDataJournal',
        '--symbol-prefix','cp_data_journal_','--emit-abi','journal','--static-lib','journal/libjournal.a')
    (work/'owner.rs').write_text(Path('oracle/owner.rs').read_text())
    execute(2,'rustc','--edition=2021','-O','owner.rs','-Lnative=journal','-lstatic=journal','-o','owner',*(['--cfg','limited'] if limited else []))
    execute(2,'./owner')

if __name__=='__main__':
    with tempfile.TemporaryDirectory() as tmp:
        for limited in (False,True):
            check_owner(lambda rung,*cmd,cwd:subprocess.run(cmd,cwd=cwd,check=True),Path(tmp),os.environ['LASER'],limited)
