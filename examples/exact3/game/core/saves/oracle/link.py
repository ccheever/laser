"""Discover hashed and unhashed artifacts from Cargo's actual messages."""
import json
from pathlib import Path
import sys

artifacts = [Path(f) for line in open(sys.argv[1]) for f in json.loads(line).get('filenames', [])]
for directory in sorted({p.parent for p in artifacts}):
    print('-Ldependency=' + str(directory))
for name in sys.argv[2:]:
    lib, = [p for p in artifacts if (p.stem == 'lib' + name or p.name.startswith('lib' + name + '-')) and p.suffix == '.rlib']
    print('--extern')
    print(name + '=' + str(lib))
