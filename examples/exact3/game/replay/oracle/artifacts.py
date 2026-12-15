"""Use only libraries reported by this invocation of pinned Cargo."""
from pathlib import Path
import json

def libraries(messages):
    roots = set()
    named = {}
    required = {'exact_game_'+name for name in ('data','core','replay')}
    for line in messages.splitlines():
        item = json.loads(line)
        if item['reason'] != 'compiler-artifact':
            continue
        name = item['target']['name']
        for path in map(Path,item['filenames']):
            if path.suffix in ('.rlib','.so','.dylib','.dll'):
                roots.add(path.parent)
            if name in required and path.suffix == '.rlib':
                assert name not in named, name
                named[name] = path
    assert named.keys() == required, named
    args = []
    for directory in sorted(roots):
        args.extend(['-L',f'dependency={directory}'])
    for name,path in sorted(named.items()):
        args.extend(['--extern',f'{name}={path}'])
    return args
