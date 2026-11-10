"""Existing tile timing protocol, with uptime and explicit bounded lock ownership."""
import contextlib
import datetime
import json
import os
from pathlib import Path
import subprocess
import time

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
STAGE = Path.home() / 'projects/laser-lanes/_src/b0'
TILE = STAGE / 'bench/tile'
LOCK = Path.home() / 'projects/laser-lanes/.gpu-timing.lock'


def snapshot():
    return dict(utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                uptime=subprocess.check_output(['uptime'], text=True).strip(),
                load=os.getloadavg(), processes=subprocess.check_output(
                    ['ps', '-axo', 'pid,ppid,%cpu,comm'], text=True).splitlines())


def run(argv, output, timeout=480, env=None, cwd=STAGE, check=True):
    output.parent.mkdir(parents=True, exist_ok=True)
    record = dict(argv=list(map(str, argv)), cwd=str(cwd), before=snapshot(),
                  unofficial='Studio A, shared')
    start = time.monotonic()
    with output.open('w') as out, Path(str(output)+'.stderr').open('w') as err:
        process = subprocess.Popen(argv, cwd=cwd, env=env, stdout=out, stderr=err)
        record['pid'] = process.pid
        try:
            status = process.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()
            status = -999
    record.update(status=status, elapsed_s=time.monotonic()-start, after=snapshot())
    Path(str(output)+'.command.json').write_text(json.dumps(record, separators=(',', ':'))+'\n')
    print(output.name, status, round(record['elapsed_s'], 2), flush=True)
    if status and check:
        raise RuntimeError('Command failed: '+str(output))
    return status


@contextlib.contextmanager
def locked(output):
    while True:
        try:
            LOCK.mkdir()
            break
        except FileExistsError:
            print('GPU timing lock busy; retry in 15 seconds', flush=True)
            time.sleep(15)
    start = time.monotonic()
    record = dict(pid=os.getpid(), before=snapshot(), lock=str(LOCK), unofficial=True)
    try:
        yield start
    finally:
        record.update(elapsed_s=time.monotonic()-start, after=snapshot())
        LOCK.rmdir()
        output.write_text(json.dumps(record, separators=(',', ':'))+'\n')
        if record['elapsed_s'] > 540:
            raise RuntimeError('Epoch exceeded nine minutes')
