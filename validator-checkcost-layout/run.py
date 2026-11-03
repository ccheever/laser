#!/usr/bin/env python3
"""[observed] Run only this package's Lean commands, singly, under 40 GB."""
import ctypes
import datetime
import json
import os
from pathlib import Path
import signal
import struct
import subprocess
import sys
import time
from observe import workloads

PACKAGE = Path(__file__).resolve().parent
ROOT = PACKAGE.parent
RAW = ROOT / 'raw/ck1l'
GUARD = Path.home() / 'projects/laser-lanes/_orch/lean-guard.py'
LIB = ctypes.CDLL('/usr/lib/libproc.dylib', use_errno=True)
DEADLINE = datetime.datetime(2026, 11, 3, 6, 17, 39, tzinfo=datetime.timezone.utc).timestamp()


def snapshot():
    paths = [ROOT/'raw/cc0b/progress.txt', ROOT/'raw/cc0b/s6final-fresh.log',
             ROOT/'raw/cc0b/s6final-fresh.out',
             ROOT/'raw/cc0w/layout-populate-orch1.driver.out']
    return {'utc': datetime.datetime.now(datetime.timezone.utc).isoformat(),
            'processes': workloads(),
            'uptime': subprocess.check_output(['uptime'], text=True).strip(),
            'other_work': {str(p.relative_to(ROOT)): {
                'bytes': p.stat().st_size, 'tail': p.read_text(errors='replace')[-1500:]}
                for p in paths if p.exists()}}


def tree(root):
    pending, found = [root], []
    while pending:
        pid = pending.pop()
        if pid in found:
            continue
        found.append(pid)
        buf = (ctypes.c_int * 4096)()
        if LIB.proc_listchildpids(pid, buf, ctypes.sizeof(buf)) > 0:
            pending.extend(p for p in buf if p > 0)
    return found


def rss(pid):
    buf = ctypes.create_string_buffer(4096)
    if LIB.proc_pid_rusage(pid, 2, buf) != 0:
        return 0
    return struct.unpack_from('Q', buf.raw, 64)[0]


def run(tag, command):
    if time.time() >= DEADLINE - 20:
        raise SystemExit('lane deadline')
    if (RAW/(tag+'.json')).exists():
        raise SystemExit('refusing to overwrite run tag: '+tag)
    meta = {'tag': tag, 'cwd': str(PACKAGE), 'start': snapshot(),
            'command': ['python3', str(GUARD), str(RAW/(tag+'.log')), *command],
            'environment': {'LAKE_JOBS': '1', 'LEAN_NUM_THREADS': '1', 'LEAN_GUARD_GB': '40', 'LEAN_GUARD_JOBS': '1'}}
    start = time.monotonic()
    with (RAW/(tag+'.guard.txt')).open('w') as out:
        child = subprocess.Popen(meta['command'], cwd=PACKAGE,
                                 env={**os.environ, **meta['environment']},
                                 stdout=out, stderr=subprocess.STDOUT)
        meta['guard_pid_recorded_at_launch'] = child.pid
        (RAW/(tag+'.json')).write_text(json.dumps(meta, indent=2)+'\n')
        peak = 0
        with (RAW/(tag+'.rss.jsonl')).open('w') as samples:
            while child.poll() is None:
                used = sum(rss(p) for p in tree(os.getpid()))
                peak = max(peak, used)
                samples.write(json.dumps({'wall_s': time.monotonic()-start,
                                          'mono_ns': time.monotonic_ns(),
                                          'rss_bytes': used})+'\n')
                if used > 39.8e9 or time.time() >= DEADLINE-15:
                    for pid in reversed(tree(child.pid)):
                        try:
                            os.kill(pid, signal.SIGTERM)
                        except ProcessLookupError:
                            pass
                    meta['stopped'] = 'aggregate memory or deadline'
                time.sleep(.1)
        meta.update(rc=child.wait(), wall_s=time.monotonic()-start,
                    peak_tree_gb=peak/1e9, end=snapshot())
    log = (RAW/(tag+'.log')).read_text(errors='replace')
    for line in log.splitlines():
        if line.startswith('RESULT\t'):
            meta['kernel_s'] = int(line.split('\t')[-1])/1e9
    events = RAW/(tag+'.tsv')
    if events.exists():
        rows = [line.split('\t') for line in events.read_text().splitlines()
                if line.startswith('end\t')]
        meta['kernel_s'] = sum(int(row[5]) for row in rows)/1e9
        meta['checked_units'] = len(rows)
        meta['largest_unit'] = max(
            [{'name': row[3], 'kernel_s': int(row[5])/1e9} for row in rows],
            key=lambda row: row['kernel_s'], default=None)
    (RAW/(tag+'.json')).write_text(json.dumps(meta, indent=2)+'\n')
    print(tag, meta['rc'], round(meta['wall_s'], 3),
          meta.get('kernel_s'), round(meta['peak_tree_gb'], 3), flush=True)
    if meta['rc']:
        print(log[-5000:], flush=True)
        raise SystemExit(meta['rc'])
    return meta


if __name__ == '__main__':
    tag, *command = sys.argv[1:]
    run(tag, command)
