"""Write a rustc response file from this Cargo invocation's artifacts."""
from pathlib import Path
import json, sys

wanted = set(sys.argv[1:])
externs = {}
directories = set()
for line in sys.stdin:
    event = json.loads(line)
    if event['reason'] != 'compiler-artifact':
        continue
    name = event['target']['name']
    for path in map(Path, event['filenames']):
        if path.suffix not in ('.rlib', '.rmeta', '.dylib', '.so'):
            continue
        directories.add(path.parent)
        if path.suffix == '.rlib' and name in wanted:
            if externs.setdefault(name, path) != path:
                raise SystemExit(f'ambiguous dependency {name}')
if wanted != externs.keys():
    raise SystemExit(f'missing dependencies {wanted - externs.keys()}')
for directory in sorted(directories):
    print(f'-Ldependency={directory}')
for name, path in sorted(externs.items()):
    print('--extern')
    print(f'{name}={path}')
