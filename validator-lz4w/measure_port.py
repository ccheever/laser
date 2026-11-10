#!/usr/bin/env python3
"""Unofficial, sampled aggregate-RSS measurements on the shared Studio A.
Usage, repository root: python3 validator-lz4w/measure_port.py TAG PACKAGE heavy|light COMMAND...
Prepare baseline sources: python3 validator-lz4w/measure_port.py --prepare-baseline
Heavy steps hold the machine-wide lock until exit, retrying once per minute.
LAKE_JOBS=1 and LEAN_NUM_THREADS=1; scheduler commands specify their own four workers.
Outputs and temporary files stay under raw/port1a/. GB means 10**9 bytes.
"""
# @ref LLP 0010.002#3-stages — record full wall time, total RSS and uptime.
import ctypes, datetime, json, os, signal, struct, subprocess, sys, time
from pathlib import Path
ROOT = Path(__file__).resolve().parent.parent
RAW = ROOT/'raw/port1a'
if sys.argv[1:] == ['--prepare-baseline']:
    from check_port import blobs, git
    base = json.loads((ROOT/'validator-lz4w/statement-pins.json').read_text())['baseline']
    destination = RAW/'baseline'
    assert not destination.exists(), 'baseline directory already exists; preserving it'
    paths = git('ls-tree', '-r', '--name-only', base, '--', 'validator-lz4w').decode().splitlines()
    paths = [p for p in paths if p.endswith(('.lean', '.toml', 'lean-toolchain', 'lake-manifest.json'))]
    for path, data in blobs(base, paths).items():
        relative = Path(path).relative_to('validator-lz4w')
        if relative.name in ['lakefile.toml', 'lake-manifest.json']:
            text = data.decode().replace('../validator-lz4', str(ROOT/'validator-lz4'))
            data = text.replace('../validator', str(ROOT/'validator')).encode()
        output = destination/relative
        output.parent.mkdir(parents=True, exist_ok=True)
        output.write_bytes(data)
    print(destination)
    sys.exit(0)
tag, cwd, heavy, *command = sys.argv[1:]
assert heavy in ['heavy', 'light']
(RAW/'tmp').mkdir(parents=True, exist_ok=True)
assert not (RAW/(tag+'.json')).exists(), 'measurement tag already exists'
lock = ROOT.parent/'_locks/heavy'
if heavy == 'heavy':
    lock.parent.mkdir(exist_ok=True)
    while True:
        try:
            lock.mkdir()
            break
        except FileExistsError:
            print('Waiting for machine heavy lock', flush=True)
            time.sleep(60)
lib = ctypes.CDLL('/usr/lib/libproc.dylib')
def children(pid):
    found, pending = set(), [pid]
    while pending:
        p = pending.pop()
        if p in found: continue
        found.add(p)
        buf = (ctypes.c_int * 4096)()
        lib.proc_listchildpids(p, buf, ctypes.sizeof(buf))
        pending.extend(x for x in buf if x > 0)
    return found
def rss(pid):
    buf = ctypes.create_string_buffer(4096)
    if lib.proc_pid_rusage(pid, 2, buf) != 0: return 0
    return struct.unpack_from('Q', buf.raw, 64)[0]
def uptime(): return subprocess.check_output(['uptime'], text=True).strip()
meta = {'tag':tag, 'command':command, 'cwd':cwd, 'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),
        'uptime_start':uptime(), 'unofficial':True, 'heavy_lock':heavy == 'heavy'}
env = {**os.environ, 'TMPDIR':str(RAW/'tmp'), 'LAKE_JOBS':'1', 'LEAN_NUM_THREADS':'1',
       'LEAN_GUARD_PATH':str(ROOT/'validator-lz4w/tools/guard.py')}
start = time.monotonic()
try:
    with (RAW/(tag+'.log')).open('w') as out, (RAW/(tag+'.samples.jsonl')).open('w') as samples:
        p = subprocess.Popen(command, cwd=ROOT/cwd, env=env, stdout=out, stderr=subprocess.STDOUT,
                             start_new_session=True)
        (RAW/(tag+'.pid')).write_text(str(p.pid))
        def stop(sig, frame): os.killpg(p.pid, sig)
        signal.signal(signal.SIGTERM, stop); signal.signal(signal.SIGINT, stop)
        peak = 0
        while True:
            result = os.wait4(p.pid, os.WNOHANG)
            if result[0]: break
            sizes = {pid:rss(pid) for pid in children(p.pid)}
            total = sum(sizes.values()) + rss(os.getpid())
            peak = max(peak, total)
            samples.write(json.dumps({'t':time.monotonic()-start, 'rss':sizes,'total':total})+'\n')
            samples.flush()
            time.sleep(.25)
        rc = os.waitstatus_to_exitcode(result[1])
        meta.update(rc=rc, wall_s=time.monotonic()-start, peak_bytes=max(peak,result[2].ru_maxrss),
                    wait4_maxrss_bytes=result[2].ru_maxrss, uptime_end=uptime())
finally:
    if heavy == 'heavy': lock.rmdir()
    (RAW/(tag+'.json')).write_text(json.dumps(meta, indent=2)+'\n')
print(json.dumps(meta), flush=True)
sys.exit(rc)
