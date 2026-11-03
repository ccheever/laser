#!/usr/bin/env python3
"""[observed] Read-only samples of the two specified concurrent workloads."""
import ctypes
import datetime
import json
from pathlib import Path
import struct
import time

RAW = Path(__file__).resolve().parent.parent/'raw/ck1l'
LIB = ctypes.CDLL('/usr/lib/libproc.dylib', use_errno=True)
# [observed] Captured via proc_listpids/proc_pidpath at 01:18 UTC; never signal these.
PIDS = {16368: 's6final-fresh'}


def descendants(root):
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


def workloads():
    result = {label: sample(pid) for pid, label in PIDS.items()}
    candidates = [p for base in ['cc0w', 'ck1e'] for p in (RAW.parent/base).glob('layout-populate-orch*/meta.json')]
    if candidates:
        latest = max(candidates, key=lambda p: p.stat().st_mtime_ns)
        meta = json.loads(latest.read_text())
        result['cache_metadata'] = {'path': str(latest), 'status': meta.get('status'),
                                    'phase': meta.get('phase'), 'driver_pid': meta.get('pid')}
        for pid in descendants(meta['pid']):
            data = sample(pid)
            if data['executable'].endswith('/lean'):
                result['cache-lean-'+str(pid)] = data
    return result


def sample(pid):
    info = ctypes.create_string_buffer(4096)
    path = ctypes.create_string_buffer(4096)
    usage = ctypes.create_string_buffer(4096)
    got = LIB.proc_pidinfo(pid, 3, 0, info, 4096)
    LIB.proc_pidpath(pid, path, 4096)
    ok = LIB.proc_pid_rusage(pid, 2, usage) == 0
    status = struct.unpack_from('I', info.raw, 4)[0] if got else None
    return {'pid': pid, 'executable': path.value.decode(errors='replace'),
            'bsd_status': status, 'state': {1: 'idle', 2: 'run', 3: 'sleep',
                4: 'stop', 5: 'zombie'}.get(status, 'unavailable'),
            'rss_gb': struct.unpack_from('Q', usage.raw, 64)[0]/1e9 if ok else None,
            'cpu_s': sum(struct.unpack_from('QQ', usage.raw, 16))/1e9 if ok else None}


if __name__ == '__main__':
    with (RAW/'other-work.jsonl').open('a') as out:
        while not (RAW/'observer-stop').exists():
            out.write(json.dumps({'utc': datetime.datetime.now(datetime.timezone.utc).isoformat(),
                                  'processes': workloads()})+'\n')
            out.flush()
            time.sleep(5)
