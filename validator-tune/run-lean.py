#!/usr/bin/env python3
"""Serialize owned Lean jobs, record commands/resources, stop beyond 55 GB.

@ref LLP 0002.003#31-the-theorem-and-its-trusted-base — ordinary Lean checking only.
"""
import datetime
import ctypes
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import time


def main():
    package = Path(__file__).resolve().parent
    raw = package / 'raw/tune'
    lock = raw / 'owned-lean.lock'
    lock.mkdir()  # A live or stale lock is investigated; never delete another job's lock.
    (lock / 'pid').write_text(str(os.getpid())+'\n')
    command = ['lake', *sys.argv[1:]]
    start = time.time()
    stamp = datetime.datetime.now(datetime.timezone.utc).isoformat()
    label = str(time.time_ns())
    logs = raw / 'proof-logs'
    logs.mkdir(exist_ok=True)
    lib = ctypes.CDLL('/usr/lib/libproc.dylib')
    lib.proc_listchildpids.argtypes = [ctypes.c_int,ctypes.c_void_p,ctypes.c_int]
    lib.proc_pidinfo.argtypes = [ctypes.c_int,ctypes.c_int,ctypes.c_ulonglong,ctypes.c_void_p,ctypes.c_int]
    class Task(ctypes.Structure):
        _fields_ = [('virtual',ctypes.c_uint64),('resident',ctypes.c_uint64),('rest',ctypes.c_byte*80)]
    peak = 0
    stopped = None
    try:
        with (logs / (label+'.log')).open('w') as log:
            proc = subprocess.Popen(command,cwd=package,stdout=log,stderr=subprocess.STDOUT,
                start_new_session=True,env={**os.environ,'LEAN_NUM_THREADS':'1','LAKE_JOBS':'1'})
            (raw / 'lean-pid.txt').write_text(str(proc.pid)+'\n')
            while proc.poll() is None:
                pending = [proc.pid]
                seen = set()
                while pending:
                    pid = pending.pop()
                    if pid in seen:
                        continue
                    seen.add(pid)
                    children = (ctypes.c_int*512)()
                    count = lib.proc_listchildpids(pid,children,ctypes.sizeof(children))
                    pending.extend(list(children)[:max(0,count)])
                    task = Task()
                    if lib.proc_pidinfo(pid,4,0,ctypes.byref(task),ctypes.sizeof(task)) > 0:
                        peak = max(peak,task.resident)
                if peak > 55_000_000_000:
                    stopped = 'owned process exceeded 55 GB RSS'
                if time.time() >= datetime.datetime(2026,10,29,9,28,12,tzinfo=datetime.timezone.utc).timestamp():
                    stopped = 'eight-hour deadline'
                if stopped:
                    os.killpg(proc.pid,signal.SIGTERM)
                    proc.wait()
                time.sleep(.5)
        record = dict(startedUTC=stamp,command=command,exit=proc.returncode,
            elapsedSeconds=time.time()-start,peakRSS=peak,stopped=stopped,log=str(logs / (label+'.log')))
        with (raw / 'verification-commands.jsonl').open('a') as out:
            out.write(json.dumps(record)+'\n')
        print(json.dumps(record),flush=True)
        content = (logs / (label+'.log')).read_text()
        if proc.returncode:
            print(content[-10000:],flush=True)
        else:
            print('\n'.join(line for line in content.splitlines() if 'STune' in line or line.startswith('Build completed')),flush=True)
        return proc.returncode
    finally:
        if 'proc' in locals() and proc.poll() is None:
            os.killpg(proc.pid,signal.SIGTERM)
            proc.wait()
        (lock / 'pid').unlink()
        lock.rmdir()


if __name__ == '__main__':
    raise SystemExit(main())
