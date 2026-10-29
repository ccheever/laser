#!/usr/bin/env python3
"""Run one owned Lean command with a 38 GB RSS stop and a UTC ledger.

@ref LLP 0002.003#31-the-theorem-and-its-trusted-base — record ordinary kernel checking.
"""
import ctypes
import datetime
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import time


def main():
    directory = Path(__file__).resolve().parent
    package = directory.parents[2]
    raw = directory / 'raw'
    raw.mkdir(exist_ok=True)
    lock = raw / 'lean.lock'
    lock.mkdir()
    (lock / 'pid').write_text(str(os.getpid()) + '\n')
    command = ['lake', *sys.argv[1:]]
    start = time.time()
    stamp = datetime.datetime.now(datetime.timezone.utc).isoformat()
    log_path = raw / (str(time.time_ns()) + '.log')
    lib = ctypes.CDLL('/usr/lib/libproc.dylib')
    lib.proc_listchildpids.argtypes = [ctypes.c_int, ctypes.c_void_p, ctypes.c_int]
    lib.proc_pidpath.argtypes = [ctypes.c_int, ctypes.c_void_p, ctypes.c_uint32]
    lib.proc_pidinfo.argtypes = [ctypes.c_int, ctypes.c_int, ctypes.c_ulonglong,
                               ctypes.c_void_p, ctypes.c_int]

    class Task(ctypes.Structure):
        _fields_ = [('virtual', ctypes.c_uint64), ('resident', ctypes.c_uint64),
                    ('rest', ctypes.c_byte * 80)]

    peak = 0
    stopped = None
    try:
        with log_path.open('w') as log:
            proc = subprocess.Popen(command, cwd=package, stdout=log,
                                    stderr=subprocess.STDOUT, start_new_session=True,
                                    env={**os.environ, 'LEAN_NUM_THREADS': '1',
                                         'LAKE_JOBS': '1'})
            (raw / 'pid').write_text(str(proc.pid) + '\n')
            while proc.poll() is None:
                pending = [proc.pid]
                seen = set()
                lean_count = 0
                while pending:
                    pid = pending.pop()
                    if pid in seen:
                        continue
                    seen.add(pid)
                    children = (ctypes.c_int * 512)()
                    count = lib.proc_listchildpids(pid, children, ctypes.sizeof(children))
                    pending.extend(list(children)[:max(0, count)])
                    executable = ctypes.create_string_buffer(4096)
                    if lib.proc_pidpath(pid, executable, len(executable)) > 0:
                        lean_count += Path(os.fsdecode(executable.value)).name == 'lean'
                    task = Task()
                    if lib.proc_pidinfo(pid, 4, 0, ctypes.byref(task), ctypes.sizeof(task)) > 0:
                        peak = max(peak, task.resident)
                if lean_count > 1:
                    stopped = 'owned command started more than one Lean process'
                if peak > 38_000_000_000:
                    stopped = 'owned process exceeded 38 GB RSS'
                if stopped:
                    os.killpg(proc.pid, signal.SIGTERM)
                    proc.wait()
                time.sleep(0.5)
        record = dict(startedUTC=stamp, command=command, exit=proc.returncode,
                      elapsedSeconds=time.time() - start, peakRSS=peak,
                      stopped=stopped, log=str(log_path))
        with (raw / 'commands.jsonl').open('a') as output:
            output.write(json.dumps(record) + '\n')
        print(json.dumps(record), flush=True)
        print(log_path.read_text()[-22000:], flush=True)
        return proc.returncode
    finally:
        if 'proc' in locals() and proc.poll() is None:
            os.killpg(proc.pid, signal.SIGTERM)
            proc.wait()
        (lock / 'pid').unlink()
        lock.rmdir()


if __name__ == '__main__':
    raise SystemExit(main())
