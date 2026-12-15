import os, random, re
from pathlib import Path
tests=Path(os.environ['RUST_TREE'])/'contract/syntax/tests'
for path in sorted(tests.rglob('*.rs')):
    for line in path.read_text().splitlines():
        for m in re.finditer(r'(?:\([a-z, ]*\)|\b[a-zA-Z_]\w*) =>',line):
            print(m[0])
for row in ('','x','() =>','(a, b, c) =>','(a,) =>','(a, b','(0) =>','(a b) =>',
            'enum X = | A',r'enum X =\n  | Z','enum X = "A"','enum X = a','case _',
            '{ ; : /- case X','case some(x)','case "a"',r':\n  /- a\nA','A _ a Z z @'):
    print(row)
rng=random.Random(1196)
for i in range(24):
    print(' '.join(rng.choices('case some _ A /- | => : , x ( )'.split(),k=5)))
