"""Compiler flags for private-state observers built from an isolated Core copy."""
from pathlib import Path
import json


def rustc(out):
    deps = {'exact_game_'+n for n in ('data', 'derive', 'math', 'store', 'durable')}
    libs = {}
    dirs = set()
    for line in (out/'order/libs.jsonl').read_text().splitlines():
        item = json.loads(line)
        if item.get('reason') != 'compiler-artifact':
            continue
        name = item['target']['name']
        for filename in item['filenames']:
            path = Path(filename)
            dirs.add(path.parent)
            if name in deps and path.suffix in ('.rlib', '.so', '.dylib'):
                libs[name] = path
    assert libs.keys() == deps
    flags = ['rustc', '--edition', '2021', *[f'-Ldependency={d}' for d in sorted(dirs)]]
    flags += [f'--extern={n}={lib}' for n, lib in sorted(libs.items())]
    return flags
