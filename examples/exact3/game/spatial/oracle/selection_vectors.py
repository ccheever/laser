import sys
from pathlib import Path
d=Path(sys.argv[1])
for n,per in [(1000,1),(1000,16),(64000,1),(64000,16)]:
    for batch,force in [(0,0),(1,0)]+([(0,1)] if n==64000 and per==16 else []):
        data=(d/f'{n}-{per}-{batch}-{force}').read_bytes()
        literal='b"'+''.join('\\x%02x'%v for v in data)+'"'
        print(f'pub fn test_space_selection_{n}_{per}_{batch}_{force}() -> u32:\n\tfacets no_gc, fuel\n\treturn game_space_selection(data: {literal}, n: {n}, per: {per}, batch: {str(bool(batch)).lower()}, force: {str(bool(force)).lower()})')
