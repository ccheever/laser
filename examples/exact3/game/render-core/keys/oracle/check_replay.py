"""Preserve the first successful replay even if a later fault check stops."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

from keys_group import group, source

wasm = group.wasm
baseline = None


def capture(run, laser, root):
    global baseline
    count = wasm(run, laser, root)
    if baseline is None:
        work = Path(os.environ['TMPDIR'])
        baseline = work/'replay'
        baseline.mkdir()
        for name in ('unit.lsrk', 'tests.lsrk', 'tests.wasm'):
            shutil.copyfile(work/name, baseline/name)
        print('Clean replay in', baseline, flush=True)
    return count


def check_opener(work):
    """Require the original and T3 mutant to disagree on the Rust spans."""
    root = Path.cwd().parent
    cmd = [sys.executable, 'keys/oracle/mutate.py', str(work), 'tokens.lsrk']
    subprocess.run(cmd, cwd=root, check=True)
    # Only this private staged copy of render-core is used for the mutant.
    path = root/'keys/tokens.lsrk'
    original = path.read_bytes()
    needle = b'level+=1\n\t\t\t\t\tat+=2'
    assert original.count(needle)==1
    try:
        path.write_bytes(original.replace(needle, needle.replace(b'at+=2', b'at+=1')))
        result = subprocess.run(cmd, cwd=root, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    finally:
        path.write_bytes(original)
    (work/'T3.log').write_text(result.stdout)
    assert result.returncode and 'laser_test_rc_token_' in result.stdout and 'failed with status 0' in result.stdout, result.stdout[-800:]
    print('T3 refused by the token vectors', flush=True)


if __name__=='__main__':
    group.source = source
    group.wasm = capture
    try:
        group.main('check')
    finally:
        if baseline is not None:
            for file in baseline.iterdir():
                shutil.copyfile(file, baseline.parent/file.name)
    check_opener(baseline.parent)
    path = Path('evidence.json')
    data = json.loads(path.read_text())
    data['rungs']['2']['nested_opener'] = dict(
        command='python3 keys/oracle/mutate.py $replay tokens.lsrk',
        baseline='passed', T3='refused')
    path.write_text(json.dumps(data, indent=2)+'\n')
