"""Link a standalone probe using the artifacts of the matching Cargo build."""
import json
from pathlib import Path
import subprocess
import sys

manifest, source, binary, *objects = sys.argv[1:]
paths = set()
libraries = set()
for line in Path(manifest).read_text().splitlines():
    item = json.loads(line)
    if item['reason'] != 'compiler-artifact':
        continue
    for filename in item['filenames']:
        path = Path(filename)
        if path.suffix in ('.rlib', '.so', '.dylib', '.dll'):
            paths.add(path.parent)
        if item['target']['name'] == 'exact_model' and path.suffix == '.rlib':
            libraries.add(path)
library, = libraries
command = ['rustc', '--edition=2024', '-O', source, '--extern', f'exact_model={library}']
for path in sorted(paths):
    command.extend(['-L', f'dependency={path}'])
for path in objects:
    command.extend(['-C', f'link-arg={path}'])
subprocess.run(command + ['-o', binary], check=True)
