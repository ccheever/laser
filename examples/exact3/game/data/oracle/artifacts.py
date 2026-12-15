"""Read the fresh Cargo stream, including custom output layouts."""
import json
from pathlib import Path
import subprocess
import sys

profile, *crates = sys.argv[1:]
command = ['cargo', 'build', '--offline', '--locked', '--message-format=json-render-diagnostics']
if profile == 'release':
    command.append('--release')
for crate in crates:
    command.extend(['-p', crate])
build = subprocess.run(command, stdout=subprocess.PIPE, text=True, check=True)
search = set()
libraries = {}
for line in build.stdout.splitlines():
    row = json.loads(line)
    if row['reason'] != 'compiler-artifact':
        continue
    for filename in row['filenames']:
        file = Path(filename)
        search.add(file.parent)
        if file.suffix == '.rlib':
            libraries[row['target']['name']] = file
for directory in sorted(search):
    print('-Ldependency=' + str(directory))
for crate in crates:
    name = crate.replace('-', '_')
    print('--extern')
    print(name + '=' + str(libraries[name]))
