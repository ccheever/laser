"""Hash the mutation inputs and run the fixed replay in an isolated copy."""
import hashlib
import os
from pathlib import Path
import shutil
import subprocess as sp

def sweep(work, source, program, pin, vectors):
    dest = work/('sweep_'+source)
    dest.mkdir(exist_ok=True)
    body = Path(source+'.lsrk').read_text()
    prefix,suffix = program.split(body)
    for name, text in [('prefix',prefix),('suffix',suffix),(source+'.lsrk',body)]:
        (dest/name).write_text(text)
    for f in Path('vendor/base').glob('*.lsrk'):
        shutil.copy(f,dest)
    cmd = ('if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
           'cat prefix '+source+'.lsrk suffix > subject.lsrk && "$LASER" test subject.lsrk --json --pilot-fuel 300000000')
    h = hashlib.sha256((pin+cmd+vectors).encode())
    for f in sorted([*dest.glob('*.lsrk'),dest/'prefix',dest/'suffix',Path('oracle/sweep.py')]):
        h.update(f.read_bytes())
    ledger = Path('oracle')/(source+'.tsv')
    marker = '# '+h.hexdigest()+'\n'
    if not ledger.exists() or not ledger.read_text().startswith(marker):
        report = work/(source+'.tsv')
        call = sp.run(['kmutate',source+'.lsrk','--root','.', '--jobs','2','--max','40',
                '--run',cmd,'--out',report],cwd=dest)
        if call.returncode and (call.returncode!=1 or not report.exists() or 'SURVIVED' not in report.read_text()):
            call.check_returncode()
        ledger.write_text(marker+report.read_text())
    return ledger.read_text().splitlines()[1:]
