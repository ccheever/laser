"""Replay the reviewer's ten edits separately, with no seeded controls.

Build errors, signals, timeouts and failures in unrelated tests do not
count. The named ordinary vector replay must reject each edited program.
"""
from pathlib import Path
import shutil
import subprocess
import tempfile

root = Path(__file__).resolve().parents[1]
faults = [
    ('cmap', 37, '(g+delta)&65535', '(g+delta)'),
    ('cmap', 68, ' or gid==0', ''),
    ('tables', 33, '>as_u32', '>=as_u32'),
    ('tables', 97, '0..<16', '0..<15'),
    ('tables', 189, 'fmt==2', 'fmt==3'),
    ('certify', 58, 'bank: 1', 'bank: 0'),
    ('tables', 134, 'left==hy', 'right==hy'),
    ('cmap', 90, 'encoding!=10', 'encoding!=11'),
    ('cmap', 13, 'high=126', 'high=127'),
    ('cmap', 109, 'ct_lookup(d:, cp:, all: false, edit mask: scratch.as_mut_slice())', '65536'),
]

def replay(copy, expected=None):
    run = subprocess.run(['bash', 'oracle/sample.sh'], cwd=copy,
                         capture_output=True, text=True, timeout=120)
    if run.returncode != int(expected is not None) or (
            expected and expected not in run.stdout.splitlines()):
        raise RuntimeError((expected, run.returncode, run.stdout[-500:], run.stderr[-500:]))

with tempfile.TemporaryDirectory() as temp:
    copy = Path(temp)/'coretext'
    shutil.copytree(root, copy)
    replay(copy)
    print('Unchanged copy passed', flush=True)
    for i, (file, line, old, new) in enumerate(faults, 1):
        path = copy/(file+'.lsrk')
        original = path.read_text()
        lines = original.splitlines(keepends=True)
        assert lines[line-1].count(old) == 1
        lines[line-1] = lines[line-1].replace(old, new)
        path.write_text(''.join(lines))
        test = 'test_ct_cmap' if file == 'cmap' else 'test_ct_tables'
        replay(copy, test)
        print(f'M{i} refused by {test}', flush=True)
        path.write_text(original)
