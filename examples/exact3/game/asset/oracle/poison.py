"""R9 per adapter entry: each entry's answer must come from K.

oracle/adapter/dispatch.rs calls every public method of the overlay crate
once, each under its own K symbol. For each of those calls this runs the
dispatch binary again with GA_POISON set to the call's index: while that
one call runs, the instrumented K library (oracle/hits.py) changes every
word its symbol writes and its return value. The call's result, or its
panic, must differ from the unchanged run's. An entry that enters K and
then answers from Rust gives the same result and is refused here; the
seeded bypass P1 below is such an entry and must be refused.
"""
import json
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

# Entries whose K answer no caller can observe, each with its reason.
UNOBSERVABLE = {
    'OwnedAnimatedModel::drop': 'ga_owner_release decides only whether drop() frees the bytes itself; '
                                'the Vec field is freed by drop glue right after it either way.',
}
scratch = Path(os.environ['S'])
dispatch = str(scratch / 'dispatch')
env = dict(os.environ)
env.pop('GA_HITS', None)


def lines(extra):
    run = subprocess.run([dispatch], env={**env, **extra}, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                         text=True, timeout=120)
    return run.returncode, [l.split('\t') for l in run.stdout.splitlines() if '\t' in l]


def poisoned(i):
    try:
        code, out = lines({'GA_POISON': str(i)})
    except subprocess.TimeoutExpired:
        return i, 'timeout'
    rows = [r for r in out if r[0] == 'poisoned']
    if code != 0 or len(rows) != 1 or rows[0][1] != str(i):
        return i, f'exit {code}'
    return i, rows[0][3]


def sweep():
    code, out = lines({'GA_TRACE': '1'})
    assert code == 0, 'unchanged dispatch failed'
    calls = [r for r in out if r[0] == 'call']
    assert [int(r[1]) for r in calls] == list(range(len(calls)))
    with ThreadPoolExecutor(int(os.environ.get('JOBS', '1'))) as pool:
        got = dict(pool.map(poisoned, range(len(calls))))
    entries = []
    for _, i, label, clean in calls:
        after = got[int(i)]
        entries.append({'index': int(i), 'label': label, 'clean': clean, 'poisoned': after,
                        'refused': after != clean})
    return entries


if __name__ == '__main__':
    entries = sweep()
    same = [e for e in entries if not e['refused']]
    for e in same:
        e['reason'] = UNOBSERVABLE.get(e['label'])
    summary = {'entries': len(entries), 'refused': len(entries) - len(same), 'accepted': same}
    if len(sys.argv) > 1:
        summary['control'] = sys.argv[1]
    (scratch / ('poison.json' if len(sys.argv) == 1 else f'poison-{sys.argv[1]}.json')).write_text(
        json.dumps(summary, indent=2) + '\n')
    print(f"Per-entry K answers: {summary['refused']}/{summary['entries']} entries change when their K symbol's answer does")
    for e in same:
        print('unchanged:', e['index'], e['label'], '-', e['reason'] or 'NO REASON')
    if any(e['reason'] is None for e in same) and len(sys.argv) == 1:
        raise SystemExit(1)
