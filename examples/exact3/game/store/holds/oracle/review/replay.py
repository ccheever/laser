"""One focused replay from committed observations, with no Cargo build."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

sys.path[0] = str(Path('oracle').resolve())
import run
from dependencies import VENDOR

here = Path('holds/oracle/review')


def program(name):
    types = Path('types.lsrk')
    if name == 'owner':
        return run.join([types, 'holds/stack.lsrk', 'holds/owner.lsrk', here/'slots.lsrk']), ['test_gs_owner_slots']
    if name == 'guard':
        # Include only the guard family from this group's recorded inputs.
        code = run.join([types, 'shared/loan.lsrk', 'shared/slot.lsrk', 'holds/guard.lsrk'])
        raw = Path('holds/oracle/vectors.csv').read_text()
        replay = Path('holds/oracle/replay.lsrk').read_text().split('fn gs_probe_private')[0]
        tests = run.generate(raw)[0]
        return '\n'.join([code, replay, tests['guardops'], (here/'offset.lsrk').read_text()]), [
            'test_gs_guardops', 'test_gs_guard_offset']
    assert name == 'notice'
    code = run.join([*VENDOR, types, 'holds/location.lsrk', 'holds/refusal.lsrk',
                     'holds/notice.lsrk', 'oracle/holds/advice.lsrk', here/'notice.lsrk'])
    raw = Path('oracle/base/vectors.csv').read_text()
    return code+'\n'+run.generate(raw)[0]['advice'], ['test_gs_advice', 'test_gs_notice']


def fast(name):
    code, entries = program(name)
    wrapper = '\npub fn gs_fast() -> u32:\n'
    for entry in entries:
        wrapper += f'\tif not {entry}(): return 0\n'
    wrapper += '\treturn 1\n'
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
        source = Path(tmp)/'probe.lsrk'
        source.write_text(code+wrapper)
        result = subprocess.check_output([os.environ['LASER'], 'run', source, '--entry', 'gs_fast'], text=True)
        assert result.strip() == '1', (name,result)


def arms(name):
    code, entries = program(name)
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
        source = Path(tmp)/'probe.lsrk'
        source.write_text(code)
        import json
        result = json.loads(run.run(run.laser, 'test', source, '--json'))
        assert result['passed']==len(entries) and result['ok']
        print(name, result['passed'], result['arms'])


if __name__ == '__main__':
    name, mode = sys.argv[1:]
    fast(name)
    if mode == 'full':
        arms(name)
        if name == 'owner':
            subprocess.run([sys.executable, '-B', 'holds/oracle/slot_check.py'], check=True)
