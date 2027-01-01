"""Merge Laser files by declaration, on the real merges of the engine, and compare with git and with what the author made.

    python3 -B one/meets/declared.py REPOSITORY.git [--list]

A file is cut at the lines that begin a declaration. What stands before one (comments, blank lines) belongs to it. `use` lines are a set. Two edits to one declaration are merged by lines inside it."""
import subprocess, re, sys, json, collections, os, tempfile
G = sys.argv[1]
git = lambda *a: subprocess.run(['git', '--git-dir', G, *a], capture_output=True, text=True).stdout
HEAD = re.compile(r'^(?:pub )?(?:extern )?(?:fn|record|sum|const|law|open|table|tasks|bits|fast|type)\b\s*([\w.]+)?|^use (.*)')
def cut(text):
    out, now = [], []
    for l in text.split('\n'):
        m = HEAD.match(l)
        if m:
            # comments right above belong to what follows
            k = len(now)
            while k and now[k - 1].startswith('//'): k -= 1
            out.append(now[:k]); now = now[k:]
            out.append(None)
        now.append(l)
    out.append(now)
    res, pending, seen = {}, False, collections.Counter()
    for x in out:
        if x is None: pending = True; continue
        if not pending:
            if any(l.strip() for l in x): res[('text', len(res))] = '\n'.join(x).strip('\n')
            continue
        head = next(l for l in x if HEAD.match(l)); m = HEAD.match(head)
        key = ('use', re.sub(r'\s*//.*', '', m[2])) if m[2] else (re.sub(r'^(pub|extern) ', '', head).split()[0], m[1])
        seen[key] += 1
        res[(*key, seen[key]) if seen[key] > 1 else key] = '\n'.join(x).strip('\n'); pending = False
    return res
def inside(b, o, t):
    with tempfile.TemporaryDirectory() as d:
        ps = []
        for n, x in (('o', o), ('b', b), ('t', t)):
            p = os.path.join(d, n); open(p, 'w').write(x + '\n'); ps.append(p)
        g = subprocess.run(['git', 'merge-file', '-p', *ps], capture_output=True, text=True); return g.returncode == 0, g.stdout.rstrip('\n')
T = collections.Counter(); left = []; odd = []
for m in git('log', '--all', '--merges', '--format=%h').split():
    a, b = git('rev-parse', f'{m}^1').strip(), git('rev-parse', f'{m}^2').strip(); base = git('merge-base', a, b).strip()
    r = subprocess.run(['git', '--git-dir', G, 'merge-tree', '--write-tree', '--name-only', a, b], capture_output=True, text=True).stdout.split('\n')
    bad = {f for f in r[1:r.index('')]} if '' in r else set()
    both = set(git('diff', '--name-only', base, a).split()) & set(git('diff', '--name-only', base, b).split())
    fs = [f for f in both if re.search(r'\.lsrr?$', f) and not f.startswith('laser/')]
    if not fs: continue
    C = collections.Counter(files=len(fs), git_files=sum(f in bad for f in fs))
    for f in fs:
        B, O, Th, X = (cut(git('show', f'{c}:{f}')) for c in (base, a, b, m)); M = {}
        for k in dict.fromkeys([*B, *O, *Th]):
            x, y, z = B.get(k), O.get(k), Th.get(k)
            if y == z: w = y
            elif y == x: w = z
            elif z == x: w = y
            elif k[0] == 'use': w = y or z
            elif None in (x, y, z): w = '<<conflict>>'; C['conflicts'] += 1; left.append((m, f, k, 'one side has none' if x else 'both added'))
            else:
                ok, w = inside(x, y, z)
                C['two edits in one'] += 1
                if not ok: C['conflicts'] += 1; left.append((m, f, k, 'same lines')); w = '<<conflict>>'
            if w is not None: M[k] = w
        for k in dict.fromkeys([*M, *X]):
            if X.get(k) != M.get(k) and M.get(k) != '<<conflict>>': odd.append((m, f, k, B.get(k), O.get(k), Th.get(k), M.get(k), X.get(k)))
        C['declarations'] += len(M); C['like the author'] += sum(X.get(k) == w for k, w in M.items())
        C['other than the author'] += sum(X.get(k) != w and w != '<<conflict>>' for k, w in M.items()) + sum(k not in M for k in X)
    print(m, dict(C)); T.update(C)
print('all', dict(T)); [print('   conflict:', *x) for x in left]

if '--list' in sys.argv:
    [print('   the author made something else:', m, f, k) for m, f, k, *_ in odd]
