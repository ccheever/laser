"""Re-seed only the SURVIVED faults of a kmutate TSV and rerun CMD.
usage: resurvive.py FILE.lsrk --root DIR --tsv IN.tsv --run CMD [--jobs N] --out OUT.tsv
Faults come from kmutate's own generator (found on PATH, or at $KMUTATE),
matched by (line, was, became); --all re-seeds every row. A line that holds
the same token twice yields one fault per occurrence, matched in order."""
import argparse, concurrent.futures, os, shutil, subprocess, sys, tempfile, time
from importlib.machinery import SourceFileLoader
km = SourceFileLoader('km', os.environ.get('KMUTATE') or shutil.which('kmutate') or sys.exit('resurvive: kmutate not found')).load_module()
ap = argparse.ArgumentParser()
ap.add_argument('file'); ap.add_argument('--root'); ap.add_argument('--tsv', required=True)
ap.add_argument('--run', required=True); ap.add_argument('--jobs', type=int, default=4); ap.add_argument('--out', required=True)
ap.add_argument('--all', action='store_true', help='every row of the TSV, not only survivors')
a = ap.parse_args()
path = os.path.abspath(a.file); root = os.path.abspath(a.root); rel = os.path.relpath(path, root)
src = open(path).read()
want = []
for line in open(a.tsv).read().splitlines()[1:]:
    f = line.split('\t')
    if a.all or f[5] == 'SURVIVED':
        want.append((int(f[1]), f[3], f[4]))
picked = []
for (cls, s, e, rep) in km.faults(src):
    ln = src.count('\n', 0, s) + 1
    key = (ln, src[s:e].strip(), rep.strip() or '(removed)')
    if key in want:
        picked.append((cls, s, e, rep)); want.remove(key)
if want:
    print('unmatched:', want, file=sys.stderr)
tmp = tempfile.mkdtemp(prefix='resurvive-', dir=os.environ.get('TMPDIR'))
skip = shutil.ignore_patterns('target', '.git', 'laser-cache', 'node_modules')
def copy(name, text=None):
    d = os.path.join(tmp, name); shutil.copytree(root, d, symlinks=True, ignore=skip)
    if text is not None: open(os.path.join(d, rel), 'w').write(text)
    return d
code, secs = km.run(a.run, copy('base'), 3600)
if code != 0: sys.exit(f'base fails (exit {code})')
print(f'resurvive: {rel}: {len(picked)} faults; base passed in {secs:.0f} s', flush=True)
def one(item):
    i, (cls, s, e, rep) = item
    d = copy(f'm{i}', src[:s] + rep + src[e:])
    code, t = km.run(a.run, d, max(1200, int(secs * 4)))
    shutil.rmtree(d, ignore_errors=True)
    ln = src.count('\n', 0, s) + 1; text = src[src.rfind('\n', 0, s) + 1: src.find('\n', s)].strip()
    return (rel, ln, cls, src[s:e].strip(), rep.strip() or '(removed)', 'SURVIVED' if code == 0 else 'timeout' if code == 'timeout' else 'refused', f'{t:.0f}', text)
with concurrent.futures.ThreadPoolExecutor(a.jobs) as ex:
    rows = list(ex.map(one, enumerate(picked)))
shutil.rmtree(tmp, ignore_errors=True)
rows.sort(key=lambda r: r[1])
with open(a.out, 'w') as f:
    f.write('file\tline\tclass\twas\tbecame\tresult\tseconds\tsource\n')
    for r in rows: f.write('\t'.join(map(str, r)) + '\n')
n = {k: sum(1 for r in rows if r[5] == k) for k in ('refused', 'timeout', 'SURVIVED')}
print(f'resurvive: {rel}: {len(rows)} seeded, {n["refused"]} refused, {n["timeout"]} timed out, {n["SURVIVED"]} SURVIVED')
for r in rows:
    if r[5] == 'SURVIVED': print(f'  SURVIVED {r[0]}:{r[1]}  `{r[3]}` -> `{r[4]}`   {r[7][:110]}')
