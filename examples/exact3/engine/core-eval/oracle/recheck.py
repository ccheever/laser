"""Rebuild a private copy per edit and distinguish failed tests from build failures."""
import csv
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile


def replay(file, offset, old, new):
    source = Path(file).read_text()
    assert source[offset:offset + len(old)] == old and old != new, (file, offset)
    with tempfile.TemporaryDirectory() as tmp:
        dest = Path(tmp) / 'copy'
        shutil.copytree('.', dest)
        (dest / file).write_text(source[:offset] + new + source[offset + len(old):])
        suite = {'redirect.lsrk': 'redirect', 'shared_api.lsrk': 'shared'}.get(file, 'core')
        result = subprocess.run([sys.executable, 'oracle/km.py', suite], cwd=dest,
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    for line in result.stdout.splitlines():
        if result.returncode == 1 and re.fullmatch(r'test_\w+', line):
            return line
        if result.returncode == 3 and re.fullmatch(r'group \d+ row \d+', line):
            return line
    if result.returncode:
        raise RuntimeError((file, offset, result.returncode, result.stdout[-800:]))
    return 'SURVIVED'


def retest(row):
    file = row['file']
    start = sum(map(len, Path(file).read_text().splitlines(True)[:int(row['line'])-1]))
    return replay(file, start + int(row['column']) - 1,
                  json.loads(row['original']), json.loads(row['replacement']))


if __name__ == '__main__':
    from concurrent.futures import ThreadPoolExecutor
    with open('mutation-results.tsv') as src:
        rows = [r for r in csv.DictReader(src, delimiter='\t', quoting=csv.QUOTE_NONE)
                if '--all' in sys.argv or r['initial'] == 'SURVIVED']
    failures = 0
    with ThreadPoolExecutor(int(os.environ.get('KMUTATE_JOBS', '1'))) as workers:
        for row, result in zip(rows, workers.map(retest, rows)):
            print(row['file'], row['line'], row['column'], result, sep='\t', flush=True)
            failures += (result == 'SURVIVED') != (row['final'] == 'SURVIVED')
    sys.exit(bool(failures))
