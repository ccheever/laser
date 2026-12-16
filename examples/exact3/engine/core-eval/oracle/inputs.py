"""Name what a mutation result was computed on (WORKAROUNDS, lesson 6 of 2026-12-15).

The digest covers the mutated K file, every K test file and replay
module, the committed vectors, the suite runner, every vendored file and
the compiler pin. A result whose digest differs from the current one is
a record of an earlier sweep, not evidence about the current inputs.

    python3 oracle/inputs.py FILE [PIN]           digest of the working tree
    python3 oracle/inputs.py --rev REV FILE PIN   digest of a commit's tree
"""
import hashlib
import os
from pathlib import Path
import re
import subprocess
import sys

FIXED = ('oracle/replay.lsrk', 'oracle/shared_replay.lsrk', 'oracle/km.py', 'oracle/vectors.gz')


def chosen(paths, file):
    tests = sorted(p for p in paths if re.search(r'(^|/)\w+_test\.lsrk$', p))
    vendor = sorted(p for p in paths if p.startswith('vendor/'))
    return [file] + tests + [p for p in FIXED if p in paths] + vendor


def digest(read, paths, file, pin):
    h = hashlib.sha256()
    for path in chosen(paths, file):
        data = read(path)
        h.update(f'{path}\0{len(data)}\0'.encode())
        h.update(data)
    h.update(f'pin\0{pin}'.encode())
    return h.hexdigest()[:16]


def tree(root='.'):
    out = subprocess.run(['git', 'ls-files', '-co', '--exclude-standard'], cwd=root,
                         capture_output=True, text=True, check=True).stdout.split()
    return set(out), lambda p: Path(root, p).read_bytes()


def at(rev, root='.'):
    out = subprocess.run(['git', 'ls-tree', '-r', '--name-only', rev, '--', '.'], cwd=root,
                         capture_output=True, text=True, check=True).stdout.split()
    prefix = subprocess.run(['git', 'rev-parse', '--show-prefix'], cwd=root,
                            capture_output=True, text=True, check=True).stdout.strip()
    names = {p[len(prefix):] for p in out if p.startswith(prefix)}
    def read(p):
        return subprocess.run(['git', 'show', f'{rev}:{prefix}{p}'], cwd=root,
                              capture_output=True, check=True).stdout
    return names, read


if __name__ == '__main__':
    args = sys.argv[1:]
    if args[0] == '--rev':
        names, read = at(args[1])
        print(digest(read, names, args[2], args[3]))
    else:
        names, read = tree()
        print(digest(read, names, args[0], args[1] if len(args) > 1 else os.environ['K_PIN'][:8]))
