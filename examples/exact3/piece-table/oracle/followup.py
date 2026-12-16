"""Recheck sampled survivors against the additional private witnesses.

Run the unaltered K first. For --record, change only the exact line from
the sample. A compile error, timeout or invalidated entry is never a kill.
"""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile


def check(work, src, changed=False):
    path = work/'followup.lsrk'
    path.write_text(src)
    proc = subprocess.run([os.environ['LASER'], 'test', path, '--target=native64', '--json'],
                          capture_output=True, text=True)
    if proc.returncode not in (0, 1) or not proc.stdout:
        raise SystemExit(proc.stderr)
    info = json.loads(proc.stdout)
    entry, = info['entries']
    assert info['test_report_version'] == 2 and info['entry_errors'] == 0, entry.get('error')
    assert entry['status'] == 'complete' and not entry['fuel_exhausted']
    assert Path(entry['path']) == path and len(info['arms']) == 3
    assert entry['tests'] and all(x['status'] in ('passed','failed') for x in entry['tests'])
    failed = [x['name'] for x in entry['tests'] if x['status'] == 'failed']
    assert len(failed) == info['failed'] and info['ok'] == (not failed)
    assert bool(proc.returncode) == bool(failed)
    if not changed:
        assert not failed, failed
        print('Additional native witnesses passed:', info['passed'], flush=True)
    return failed


def run(cache, rows, record):
    results = {}
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
        work = Path(tmp)
        subprocess.run([sys.executable,'oracle/join.py',work], check=True)
        src = (work/'port.lsrk').read_text()
        replay = Path('oracle/replay.lsrk').read_text().split('pub fn test_',1)[0]
        extra = replay + (cache/'witness.lsrk').read_text()
        check(work, src + '\n' + extra)
        if record:
            for name, row in rows:
                original = Path(name).read_text()
                lines = original.splitlines(keepends=True)
                i = int(row['line'])-1
                assert lines[i].strip() == row['source'] and lines[i].count(row['was']) == 1
                original_line = lines[i].strip()
                assert src.count(original_line) == 1, original_line
                replacement = original_line.replace(row['was'], row['became'])
                case = f"{name}:{i+1} {row['was']} -> {row['became']}"
                bad = src.replace(original_line, replacement)
                failures = check(work, bad + '\n' + extra, True)
                assert failures, case
                print('Refused', case, failures, flush=True)
                results[case] = failures
    return results
