# Rerun every fault a kmutate sweep reported as SURVIVED against the current
# check, using kmutate's own fault list, for a K file unchanged since the sweep.
# usage: survivors.py FILE.lsrk PRIOR.tsv OUT.tsv [jobs]
# PRIOR is a kmutate --out table or an earlier OUT; LISTS_API names the lead's
# layout/api directory and KMUTATE the kmutate script (default: on PATH).
import importlib.machinery, importlib.util, os, shutil, subprocess, sys, tempfile, time, concurrent.futures, csv
from pathlib import Path

LISTS = str(Path(__file__).resolve().parents[1])
API = os.environ['LISTS_API']
loader = importlib.machinery.SourceFileLoader('kmutate', os.environ.get('KMUTATE') or shutil.which('kmutate'))
spec = importlib.util.spec_from_loader('kmutate', loader)
km = importlib.util.module_from_spec(spec)
loader.exec_module(km)

name, prior, out = sys.argv[1], sys.argv[2], sys.argv[3]
jobs = int(sys.argv[4]) if len(sys.argv) > 4 else 3
src = open(f'{LISTS}/{name}').read()
survived = set()
for row in csv.DictReader(open(prior), delimiter='\t'):
    if row.get('file', name) != name:
        continue
    if row['result'] == 'SURVIVED':
        survived.add((int(row['line']), row['was'], row['became']))
cands = []
for cls, s, e, rep in km.faults(src):
    key = (src.count('\n', 0, s) + 1, src[s:e].strip(), rep.strip() or '(removed)')
    if key in survived:
        cands.append((key, s, e, rep))
print(name, len(survived), 'survivor keys', len(cands), 'faults', flush=True)
root = tempfile.mkdtemp(prefix='surv-')
base = os.path.join(root, 'base')
shutil.copytree(LISTS, base, ignore=shutil.ignore_patterns('target', '.git', 'laser-cache'))
CMD = f'ulimit -t 120 && LISTS_API={API} ./check.sh vectors'

def run(d):
    t = time.time()
    p = subprocess.Popen(CMD, shell=True, cwd=d, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
    try:
        return p.wait(timeout=900), time.time() - t
    except subprocess.TimeoutExpired:
        os.killpg(p.pid, 9)
        p.wait()
        return 'timeout', time.time() - t

code, secs = run(base)
assert code == 0, ('unchanged copy fails', code)
print('unchanged copy passed in', int(secs), 's', flush=True)

def one(item):
    i, (key, s, e, rep) = item
    d = os.path.join(root, f'm{i}')
    shutil.copytree(base, d)
    open(os.path.join(d, name), 'w').write(src[:s] + rep + src[e:])
    code, secs = run(d)
    shutil.rmtree(d, ignore_errors=True)
    line = src[src.rfind('\n', 0, s) + 1: src.find('\n', s)].strip()
    result = 'SURVIVED' if code == 0 else 'timeout' if code == 'timeout' else 'refused'
    return (name, key[0], key[1], key[2], result, int(secs), line)

with concurrent.futures.ThreadPoolExecutor(jobs) as ex:
    rows = list(ex.map(one, enumerate(cands)))
shutil.rmtree(root, ignore_errors=True)
with open(out, 'w') as f:
    f.write('file\tline\twas\tbecame\tresult\tseconds\tsource\n')
    for r in sorted(rows, key=lambda r: r[1]):
        f.write('\t'.join(map(str, r)) + '\n')
n = {k: sum(r[4] == k for r in rows) for k in ('refused', 'timeout', 'SURVIVED')}
print(name, n)
