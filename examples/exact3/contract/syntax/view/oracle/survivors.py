"""Every fault a kmutate sweep once accepted must now fail the copied trial.

oracle/survivors.tsv lists file, line, was and became as kmutate printed them.
Each row is located again with kmutate's own fault list, applied to a fresh
copy of this directory and run through oracle/trial.py, which must fail.
Faults that change nothing observable are in ../mutation-survivors.tsv
instead, with the reason; they are not run here.
"""
from pathlib import Path
import concurrent.futures, csv, importlib.machinery, importlib.util, os, shutil, signal, subprocess, sys
root = Path(__file__).resolve().parents[1]
work = Path(os.environ['VIEW_WORK'])
tool = shutil.which('kmutate')
assert tool, 'kmutate is not on PATH'
loader = importlib.machinery.SourceFileLoader('kmutate_faults', tool)
spec = importlib.util.spec_from_loader('kmutate_faults', loader)
km = importlib.util.module_from_spec(spec)
loader.exec_module(km)

def cases():
    with open(root / 'oracle/survivors.tsv') as stream:
        rows = list(csv.DictReader(stream, delimiter='\t'))
    assert rows
    seen = set()
    for n, row in enumerate(rows):
        src = (root / row['file']).read_text()
        hits = []
        for _, a, b, rep in km.faults(src):
            line = src.count('\n', 0, a) + 1
            if line == int(row['line']) and src[a:b].strip() == row['was'] and rep.strip() == row['became']:
                hits.append(src[:a] + rep + src[b:])
        assert hits, row
        for k, changed in enumerate(hits):
            if (row['file'], changed) in seen:
                continue
            seen.add((row['file'], changed))
            yield f"{n}.{k}", row, changed

def trial(item):
    label, row, changed = item
    dest = work / f'survivor.{label}'
    shutil.rmtree(dest, ignore_errors=True)
    shutil.copytree(root, dest, ignore=shutil.ignore_patterns('__pycache__'))
    (dest / row['file']).write_text(changed)
    # trial.py compares the copy with the unchanged file kept in VIEW_WORK.
    env = dict(os.environ, VIEW_FILE=row['file'], VIEW_WORK=str(dest / 'work'))
    (dest / 'work').mkdir()
    for name in ('prefix.lsrk', 'replay.lsrk'):
        shutil.copyfile(work / name, dest / 'work' / name)
    shutil.copyfile(root / row['file'], dest / 'work' / row['file'])
    # A fault that loops forever is detected the way kmutate counts it: by
    # timeout. Kill the whole session so no native test arm is left behind.
    run = subprocess.Popen([sys.executable, '-B', 'oracle/trial.py'], cwd=dest, env=env,
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
    try:
        ok = run.wait(timeout=int(os.environ.get('VIEW_TRIAL_TIMEOUT', '600'))) != 0
        how = 'refused' if ok else 'SURVIVED'
    except subprocess.TimeoutExpired:
        os.killpg(run.pid, signal.SIGKILL)
        run.wait()
        ok, how = True, 'timed out'
    if ok:
        shutil.rmtree(dest, ignore_errors=True)
    return label, row, ok, how

failed = 0
items = list(cases())
# As kmutate does: the trial must pass on an unchanged copy of each file,
# or a fault would count as refused because the trial cannot run at all.
for name in sorted({row['file'] for _, row, _ in items}):
    label, row, ok, how = trial((f'baseline.{name}', {'file': name}, (root / name).read_text()))
    assert not ok and how == 'SURVIVED', f'{name}: the trial fails on the unchanged file ({how})'
    shutil.rmtree(work / f'survivor.baseline.{name}')
    print(name, 'baseline passes', flush=True)
with concurrent.futures.ThreadPoolExecutor(int(os.environ.get('VIEW_JOBS', '2'))) as pool:
    for label, row, ok, how in pool.map(trial, items):
        print(row['file'], row['line'], row['was'], '->', row['became'], how, flush=True)
        failed += not ok
print(len(items) - failed, 'of', len(items), 'former survivors refused')
sys.exit(1 if failed else 0)
