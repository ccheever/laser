#!/usr/bin/env python3
"""Fixtures for the rung 5 change tasks (T1 reverse cursor, T3 note field), from tools/oracle.py with feature flags."""
import os, random, sys
sys.path.insert(0, os.path.dirname(__file__))
import oracle
from gen_fixtures import put, name

def emit(path, lines, features):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path + '.ops', 'w', newline='').write(''.join(l + '\n' for l in lines))
    out = []
    oracle.run(lines, out.append, features)
    open(path + '.out', 'w', newline='').write(''.join(l + '\n' for l in out))

def t1(r):
    S = {}
    L = [put(r, k) for k in r.sample(range(200), 60)]
    L += ['ropen a 100', 'next a', 'next a', 'next a', 'ropen b 0', 'next b', 'ropen c 18446744073709551615', 'next c', 'next c',
          'open d 50', 'next d', 'next a', 'get 3', 'next a', put(r, 7), 'next a', 'next c', 'next d', 'ropen a 5', 'next a',
          'next a', 'next a', 'next a', 'next a', 'next a', 'next a', 'close a', 'next a', 'ropen A 5', 'ropen x', 'ropen x -1']
    S['01-reverse'] = L
    keys = r.sample(range(5000), 300)
    L = [put(r, k) for k in keys] + ['ropen z 2500']
    L += ['next z'] * 80 + ['del 99999', 'next z', f'del {keys[0]}', 'next z', 'ropen z 2500'] + ['next z'] * 5
    S['02-reverse-large'] = L
    return S

def t3(r):
    S = {}
    notes = ['hello!', 'a=b', '#hash', '~' * 200, 'x']
    L = []
    for i, k in enumerate(r.sample(range(100), 25)):
        L.append(put(r, k) + (f' note={notes[i % 5]}' if i % 3 else ''))
    L += ['scan 0 100', 'put 1 a 1 - note=', 'put 1 a 1 - note=' + 'y' * 201, 'put 1 a 1 - note=a b', 'put 1 a 1 - nota=x',
          'put 1 a 1 - note=ok', 'get 1', 'put 1 a 1 -', 'get 1', 'save']
    out = []
    oracle.run(L, out.append, ('T3',))
    img = out[-1].split(' ', 1)[1]
    L += ['del 1', f'load {img}', 'scan 0 100', 'stats', 'check']
    # a version 1 image saved before the change
    v1 = [put(r, k) for k in range(10, 20)] + ['save']
    out = []
    oracle.run(v1, out.append, ())
    img1 = out[-1].split(' ', 1)[1]
    L += [f'load {img1}', 'scan 0 100', put(r, 15) + ' note=added', 'get 15', 'save',
          'load ' + img[:10] + '03' + img[12:], 'load ' + img1[:-2] + 'ff', 'count']
    S['01-notes'] = L
    return S

if __name__ == '__main__':
    root = os.path.join(os.path.dirname(__file__), '..', 'changes')
    for kind, seed in (('public', 11), ('withheld', 12)):
        r = random.Random(seed)
        for nm, L in t1(r).items():
            emit(os.path.join(root, 'T1', kind, nm), L, ('T1',))
        for nm, L in t3(r).items():
            emit(os.path.join(root, 'T3', kind, nm), L, ('T3',))
    print('change fixtures written')
