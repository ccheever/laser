"""Use the files Cargo actually emitted, including dependency search paths."""
import json
from pathlib import Path


def artifacts(messages, package):
    name = package.replace('-', '_')
    libraries = []
    directories = set()
    for line in messages.splitlines():
        record = json.loads(line)
        if record['reason'] != 'compiler-artifact':
            continue
        for filename in record['filenames']:
            path = Path(filename)
            directories.add(path.parent)
            if record['target']['name'] == name and path.suffix == '.rlib':
                libraries.append(filename)
    library, = libraries
    return f'{name}={library}', [f'-Ldependency={d}' for d in sorted(directories)]
