"""Reapply every kmutate survivor or timeout from the committed samples.

usage: python3 oracle/recheck.py [--jobs N] oracle/kmutate/*.tsv

Run from the crate directory. Each sampled fault is found again by its
class, line and text in the current source, applied to a fresh copy and
replayed with oracle/replay.py. A fault the replay still accepts must have
a row in mutation-survivors.tsv giving the reason it is the same program.
The table goes to stdout and the exit status is 1 on any unexplained
survivor or any fault that can no longer be located."""
import concurrent.futures
import csv
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
import runpy

faults = runpy.run_path(shutil.which('kmutate'))['faults']


def replay(code, name):
    with tempfile.TemporaryDirectory() as work:
        root = Path(work) / 'app'
        shutil.copytree('.', root, ignore=shutil.ignore_patterns('tests.lsrk', 'tests.wasm'))
        if name:
            (root/name).write_text(code)
        result = subprocess.run([sys.executable, 'oracle/replay.py'], cwd=root,
                                capture_output=True, text=True, timeout=1800)
        # A Node time limit failing the replay refuses a nonterminating fault.
        return 'refused' if result.returncode else 'matched'


if replay('', None) != 'matched':
    raise SystemExit('unchanged copy failed')
explained = set()
for row in csv.DictReader(open('mutation-survivors.tsv'), delimiter='\t'):
    explained.add((row['file'], row['line'], row['was'], row['became']))
jobs = 1
args = sys.argv[1:]
if args[:1] == ['--jobs']:
    jobs, args = int(args[1]), args[2:]
tasks = []
for file in args:
    for row in csv.DictReader(open(file), delimiter='\t'):
        if row['result'] == 'refused':
            continue
        name = row['file']
        source = Path(name).read_text()
        hits = [(s, e, rep) for kind, s, e, rep in faults(source)
                if str(kind) == row['class'] and source.count('\n', 0, s)+1 == int(row['line'])
                and source[s:e].strip() == row['was'] and (rep.strip() or '(removed)') == row['became']]
        tasks.append((name, row, [source[:s]+rep+source[e:] for s, e, rep in hits]))


def outcome(task):
    name, row, codes = task
    if not codes:
        return 'moved'
    return 'refused' if all(replay(code, name) == 'refused' for code in codes) else 'matched'


bad = 0
print('file', 'line', 'was', 'became', 'outcome', sep='\t')
with concurrent.futures.ThreadPoolExecutor(jobs) as pool:
    for (name, row, _), result in zip(tasks, pool.map(outcome, tasks)):
        key = (name, row['line'], row['was'], row['became'])
        if result == 'matched' and key in explained:
            result = 'equivalent'
        elif result != 'refused':
            bad += 1
        print(*key, result, sep='\t', flush=True)
sys.exit(1 if bad else 0)
