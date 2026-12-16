"""Replay both reviewers' edits separately, with no seeded controls.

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
        if i == 10: test = 'test_ct_face_identities'
        replay(copy, test)
        print(f'M{i} refused by {test}', flush=True)
        path.write_text(original)

    # Apply the second audit to whole functions in the normal library.
    # Some guards have more than one witness. sample.sh stops at the first.
    round_two = [
        ('tables', 30, '(cov>>8)!=0', '(cov>>9)!=0', 'tables'),
        ('tables', 124, ' or left>last', '', 'tables'),
        ('tables', 289, '(flags&2)', '(flags&4)', 'tables'),
        ('tables', 155, 'for r in 0..<rows', 'for r in 1..<rows', 'tables'),
        ('certify', 173, 'cp: 32)\n\t\thy=ct_gid(d: cmap, cp: 45)', 'cp: 45)\n\t\thy=ct_gid(d: cmap, cp: 32)', 'face_identities'),
        ('cmap', 67, '&0xffffffff', '', 'cmap'),
        ('tables', 87, 'target>=n', 'target>n', 'table_limits'),
        ('cmap', 35, 'g>65535', 'g>65536', 'cmap'),
        ('certify', 100, 'x<=0x482', 'x<=0x483', 'neighbor_guards'),
        ('certify', 71, 'a[6146]==as_u64(prev) and ', '', 'hyphen_identity'),
        ('certify', 84, 'x< -0.001', 'x<= -0.001', 'face_requests'),
    ]
    for i, (file, line, old, new, witness) in enumerate(round_two, 1):
        path = copy/(file+'.lsrk')
        original = path.read_text()
        lines = original.splitlines(keepends=True)
        n = line - 1
        span = old.count('\n') + 1
        target = ''.join(lines[n:n+span])
        assert target.count(old) == 1, (line, target)
        lines[n:n+span] = [target.replace(old, new)]
        path.write_text(''.join(lines))
        test = 'test_ct_' + witness
        replay(copy, test)
        print(f'A{i} refused by {test}', flush=True)
        path.write_text(original)
