"""Seed each fault of a table into a copy of the K and require the committed
vectors (oracle/regression.py) to refuse it. Rows: file, text, replacement,
and `escaped` in a fourth field when the text and replacement spell a tab or
newline as \\t or \\n (for a condition whose own line is not unique).
A row whose third field is marked `slow` must fail or exceed --timeout."""
import concurrent.futures, os, re, shutil, subprocess, sys, tempfile
from pathlib import Path

table = Path(sys.argv[1])
timeout = int(sys.argv[2]) if len(sys.argv) > 2 else 900
# Two seeded copies run at once (MUTANTS_JOBS); results print in table order.
jobs = int(os.environ.get('MUTANTS_JOBS', '2'))
here = Path.cwd()


def seed(row):
    fields = row.split('\t')
    name, old, new = fields[:3]
    if fields[3:4] == ['escaped']:
        old, new = (f.replace('\\t', '\t').replace('\\n', '\n') for f in (old, new))
    text = (here / name).read_text()
    assert text.count(old) == 1, (name, old)
    with tempfile.TemporaryDirectory(dir=os.environ.get('TMPDIR')) as tmp:
        copy = Path(tmp) / 'k'
        shutil.copytree(here, copy, ignore=shutil.ignore_patterns('evidence.json'))
        (copy / name).write_text(text.replace(old, new, 1))
        try:
            p = subprocess.run([sys.executable, 'oracle/regression.py'], cwd=copy, capture_output=True, text=True, timeout=timeout)
            survived = p.returncode == 0
            # The refusal's own words, so that a crash or a kill under load
            # is told apart from a vector that failed.
            lines = [l.strip() for l in (p.stdout + p.stderr).splitlines() if l.strip()]
            named = [l for l in lines if re.search(r'\bcase\b|\btrace \d|transcript \d|assertion|K test failed|mismatch in|differ', l)]
            reason = (named or lines or [f'exit {p.returncode}'])[0 if named else -1][:160]
        except subprocess.TimeoutExpired:
            survived = False
            reason = f'timeout after {timeout} s'
    return name, old, new, survived, reason


rows = [row for row in table.read_text().splitlines() if row.strip()]
refused = 0
survivors = []
with concurrent.futures.ThreadPoolExecutor(max_workers=jobs) as pool:
    for name, old, new, survived, reason in pool.map(seed, rows):
        if survived:
            survivors.append(f'{name}: {old.strip()!r} -> {new.strip()!r}')
            print('MUTATION ACCEPTED', name, old.strip(), flush=True)
            continue
        refused += 1
        print('mutation refused', name, old.strip().replace('\n', ' / '), f'({reason})', flush=True)
print(refused, 'seeded faults refused by the committed vectors')
if survivors:
    sys.exit('accepted: ' + '; '.join(survivors))
