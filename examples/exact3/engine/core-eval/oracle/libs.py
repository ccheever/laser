"""Read cargo's --message-format=json output (R1: no target/<profile>/deps).

    libs.py LIBS.json search      one -Ldependency=DIR line per output directory
    libs.py LIBS.json NAME        the one .rlib of target NAME
"""
import json
import os
import sys

messages = [json.loads(line) for line in open(sys.argv[1]) if line.startswith('{')]
if sys.argv[2] == 'search':
    dirs = set(os.path.dirname(p) for m in messages for p in m.get('filenames', []))
    for d in sorted(dirs):
        print('-Ldependency=' + d)
else:
    paths = set(p for m in messages if m.get('target', {}).get('name') == sys.argv[2]
                for p in m.get('filenames', []) if p.endswith('.rlib'))
    assert len(paths) == 1, paths
    print(paths.pop())
