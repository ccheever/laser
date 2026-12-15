"""Resolve dependencies from the actual Cargo invocations, independent of layout."""
import json
from pathlib import Path
import sys

dest = Path(sys.argv[1])
wanted = sys.argv[2:]
dirs = set()
libs = {}
for line in dest.read_text().splitlines():
    j = json.loads(line)
    if j['reason'] != 'compiler-artifact':
        continue
    for file in j['filenames']:
        path = Path(file)
        dirs.add(path.parent)
        if path.suffix == '.rlib':
            libs[j['target']['name']] = path
for path in sorted(dirs):
    print('-L')
    print('dependency=' + str(path))
for name in wanted:
    print('--extern')
    print(name + '=' + str(libs[name]))
