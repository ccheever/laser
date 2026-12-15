"""Collect focused vectors alongside the independently batched full stream."""
import os
from pathlib import Path

s = Path(os.environ['S'])
with (s/'fixtures.lsrk').open('w') as out:
    for path in sorted((s/'cases').glob('*')):
        print(f'pub fn test_op_{path.name}() -> bool:\n\tfacets no_gc, fuel', file=out)
        for line in path.read_text().splitlines():
            print('\t' + line, file=out)
        print('\treturn true\n', file=out)
