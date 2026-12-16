from pathlib import Path
import shutil
import os

root = Path(__file__).resolve().parents[1]
work = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'driver'
work.mkdir(exist_ok=True,parents=True)
lower = root/'vendor/contract/lower'

def stage():
    latest = max((root/'../../../base/snapshot').glob('[0-9]*'))
    for f in sorted((root/'vendor/base').glob('*.lsrk')):
        assert f.read_bytes()==(latest/f.name).read_bytes(), f
        print(f.name, latest.name)
        shutil.copy(f, work)
    shutil.copy(lower/'types.lsrk', work)
    source = 'from "types.lsrk" import ClDiagnostic\n'
    for name in ['bytes','error','warning_rank']:
        source += (lower/(name+'.lsrk')).read_text()+'\n'
    (work/'lower.lsrk').write_text(source)
    (work/'driver.lsrk').write_text((root/'warnings.lsrk').read_text())

if __name__ == '__main__':
    stage()
