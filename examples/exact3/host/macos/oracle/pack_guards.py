"""Repeat two faults from the decoder-only sweep after adding pack operations."""
import csv
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time


def run(root, expected):
    start = time.monotonic()
    proc = subprocess.run([sys.executable, '-B', 'oracle/focused.py', 'prebuilt'],
                          cwd=root, text=True, stdout=subprocess.PIPE, timeout=65)
    elapsed = round(time.monotonic() - start)
    result = json.loads(proc.stdout)
    assert result['fuel_exhausted'] == 0 and len(result['arms']) == 3
    assert (proc.returncode, bool(result['failed'])) == (expected, bool(expected)), result
    return elapsed


def replay(output):
    run(Path('.'), 0)
    file = Path('prebuilt.lsrk')
    source = file.read_text().splitlines(keepends=True)
    records = []
    for cond, expected in [('i!=0', 1), ('n<0', 0)]:
        index, = [i for i, line in enumerate(source) if 'if '+cond+':' in line]
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)/'case'
            shutil.copytree('.', root)
            lines = source[:]
            lines[index] = lines[index].replace(cond, 'false')
            (root/file).write_text(''.join(lines))
            seconds = run(root, expected)
            records.append([file.name, index+1, 1, cond, 'false',
                            'refused' if expected else 'SURVIVED', seconds, source[index].strip()])
    with output.open('a') as handle:
        csv.writer(handle, delimiter='\t', lineterminator='\n', quoting=csv.QUOTE_NONE,
                   quotechar=None).writerows(records)


if __name__ == '__main__':
    replay(Path(sys.argv[1]))
