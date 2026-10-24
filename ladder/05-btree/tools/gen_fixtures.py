#!/usr/bin/env python3
"""Generate fixtures/{public,withheld}/*.ops with *.out goldens, and bench/, from tools/oracle.py."""
import os, random, sys
sys.path.insert(0, os.path.dirname(__file__))
import oracle

ALPHA = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_'
U64MAX = (1 << 64) - 1

def name(r, n=None):
    return ''.join(r.choice(ALPHA) for _ in range(n or r.randint(1, 10)))

def tags(r):
    k = r.choice([0, 0, 1, 2, 3])
    return '-' if k == 0 else ','.join(name(r, r.randint(1, 6)) for _ in range(k))

def put(r, k):
    return f'put {k} {name(r)} {r.randint(-1000, 1000)} {tags(r)}'

def emit(path, lines):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path + '.ops', 'w', newline='') as f:
        f.write(''.join(l + '\n' for l in lines))
    out = []
    oracle.run(lines, out.append)
    with open(path + '.out', 'w', newline='') as f:
        f.write(''.join(l + '\n' for l in out))

def mixed(r, n, keyspace, pdel=0.35, extras=True):
    L = []
    for i in range(n):
        x = r.random()
        k = r.randrange(keyspace)
        if x < 0.5:
            L.append(put(r, k))
        elif x < 0.5 + pdel:
            L.append(f'del {k}')
        else:
            L.append(f'get {k}')
        if extras and i % 37 == 0:
            L.append('stats')
        if extras and i % 101 == 0:
            L.append('check')
    L += ['count', 'stats', 'check']
    return L

def suite(kind, seed):
    r = random.Random(seed)
    S = {}
    # 1. tiny tree, every op form
    S['01-basics'] = ['# basics', 'count', 'stats', put(r, 5), put(r, 1), put(r, 9), 'get 1', 'get 2',
                      put(r, 1), 'get 1', 'scan 0 10', 'scan 5 5', 'scan 9 1', 'del 2', 'del 1', 'count', 'stats', 'check']
    # 2. ascending inserts to several levels, stats after each 7
    L = []
    for k in range(1, 260):
        L.append(put(r, k * (3 if kind == 'withheld' else 1)))
        if k % 7 == 0:
            L.append('stats')
    S['02-ascending'] = L + ['check', 'count']
    # 3. descending
    L = []
    for k in range(300, 0, -1):
        L.append(put(r, k))
        if k % 9 == 0:
            L.append('stats')
    S['03-descending'] = L + ['check']
    # 4. random inserts then delete everything in random order (all delete cases)
    keys = r.sample(range(10000), 400)
    L = [put(r, k) for k in keys] + ['stats', 'check']
    r.shuffle(keys)
    for i, k in enumerate(keys):
        L.append(f'del {k}')
        if i % 11 == 0:
            L += ['stats', 'check']
    S['04-drain'] = L + ['count', 'stats', 'check']
    # 5. delete ascending (left-borrow and left-merge paths), 6. descending (right paths)
    base = [put(r, k) for k in range(1, 200)]
    S['05-delete-ascending'] = base + sum(([f'del {k}', 'stats'] for k in range(1, 200, 2)), []) + ['check', 'scan 0 400']
    S['06-delete-descending'] = base + sum(([f'del {k}', 'stats'] for k in range(199, 0, -3)), []) + ['check', 'scan 0 400']
    # 7. internal-key deletes: delete keys that are separators after a fill
    L = [put(r, k) for k in range(0, 500, 5)] + ['stats']
    for k in range(250, 0, -25):
        L += [f'del {k}', 'stats', 'check']
    S['07-internal-deletes'] = L
    # 8. mixed workloads
    S['08-mixed-small'] = mixed(r, 600, 60)
    S['09-mixed-large'] = mixed(r, 3000, 2000)
    # 10. scans
    L = [put(r, k) for k in r.sample(range(1000), 150)]
    for _ in range(25):
        a, b = r.randrange(1100), r.randrange(1100)
        L.append(f'scan {a} {b}')
    S['10-scans'] = L
    # 11. cursors and invalidation
    L = [put(r, k) for k in range(10, 40)]
    L += ['open a 15', 'next a', 'next a', 'open b 0', 'next b', 'next a', 'get 12', 'next a', 'count', 'next b',
          'scan 0 5', 'next a', 'del 999', 'next a', put(r, 16), 'next a', 'next b', 'open a 37', 'next a', 'next a',
          'next a', 'next a', 'next a', 'close a', 'next a', 'close a', 'close b', 'open c 100', 'next c', 'next c',
          'del 10', 'next c', 'open zz9 0', 'next zz9', 'save', 'next zz9', 'load 00', 'next zz9']
    S['11-cursors'] = L
    # 12. malformed lines
    S['12-errors'] = ['put 1 a 1', 'put 1 a 1 - extra', 'put -1 a 1 -', 'put 01 a 1 -', f'put {U64MAX + 1} a 1 -',
                      'put 1 a-b 1 -', 'put 1 ' + 'n' * 65 + ' 1 -', 'put 1 a 1 x,,y', 'put 1 a 1 ,x', 'put 1 a -0 -',
                      'put 1 a 9223372036854775808 -', 'put 1 a 1 ' + ','.join('t' for _ in range(17)), 'get', 'get x',
                      'del 1 2', 'scan 1', 'count 1', 'stats now', 'open A 1', 'open abcdefghi 1', 'next', 'close 1x',
                      'frobnicate', 'put  1 a 1 -', 'put 1 a 1 - ', 'PUT 1 a 1 -', '', '# a comment', 'count']
    # 13. boundaries
    S['13-boundaries'] = [f'put {U64MAX} {"n" * 64} 9223372036854775807 ' + ','.join(name(r, 3) for _ in range(16)),
                          'put 0 z -9223372036854775808 -', f'get {U64MAX}', 'get 0', f'scan 0 {U64MAX}',
                          'save', 'count']
    # 14. images: save, load round trip, bad images
    L = [put(r, k) for k in r.sample(range(100), 30)] + ['save']
    out = []
    oracle.run(L, out.append)
    img = out[-1].split(' ', 1)[1]
    L += ['del 3', f'load {img}', 'count', 'stats', 'check', f'load {img[:-2]}', f'load {img}00', f'load {img.upper()}',
          'load 4c4b5631', 'load 4c4b563102' + '00000000', 'load 4c4b563101' + '00000000', 'count', 'stats',
          'load 4c4b563101' + '0200000001000000000000000000000001000000000000000000' + '0100000000000000' + '00000000000000000000', 'count']
    S['14-images'] = L
    # 15. image-loaded structure differs from incremental (load inserts in key order)
    L = [put(r, k) for k in r.sample(range(1000), 120)] + ['stats', 'save']
    out = []
    oracle.run(L, out.append)
    img = out[-1].split(' ', 1)[1]
    S['15-load-structure'] = L + [f'load {img}', 'stats', 'check', 'scan 0 50']
    # 16. input rules stated in the spec (line endings, blanks, empty fields, integer spellings, tag length)
    S['16-input-rules'] = ['count\r', ' ', '   ', 'load ', 'load', 'put +1 a 1 -', 'put 1 a +1 -', 'put 1 a -0 -',
                           'put 007 a 1 -', 'put 1 a 1 ' + 'T' * 65, 'put 1 a 1 ' + 'T' * 64, 'get 1',
                           'put 2 ' + 'N' * 64 + ' -9223372036854775808 a,b', 'get 2', 'count', '#', '# x ', 'count']
    return S

def bench(seed, n):
    r = random.Random(seed)
    L = []
    for i in range(n):
        x = r.random()
        k = r.randrange(200000)
        if x < 0.45:
            L.append(f'put {k} {name(r, 8)} {r.randint(-100000, 100000)} {tags(r)}')
        elif x < 0.70:
            L.append(f'get {k}')
        elif x < 0.95:
            L.append(f'del {k}')
        elif x < 0.999:
            L.append(f'scan {k} {k + r.randint(1, 40)}')
        else:
            L += ['stats', 'count']
    L += ['count', 'stats', 'check']
    return L

if __name__ == '__main__':
    root = os.path.join(os.path.dirname(__file__), '..')
    for kind, seed in (('public', 1), ('withheld', 2)):
        for nm, lines in suite(kind, seed).items():
            emit(os.path.join(root, 'fixtures', kind, nm), lines)
    if '--no-bench' not in sys.argv:
        emit(os.path.join(root, 'bench', 'input'), bench(5, 500000))
        os.rename(os.path.join(root, 'bench', 'input.out'), os.path.join(root, 'bench', 'golden.out'))
    print('fixtures written')
